//! WASAPI. Windows lets nobody but a signed driver change the sound on its way to a device. There are
//! two ways around it. The usual one needs nothing installed: we pick up each program by itself while
//! it plays too low to be heard, see `tap.rs`. The other is for who chooses it in "Pick up from": the
//! programs play to an output that nobody listens to, a software cable or any spare one, and we pick
//! the sound up there. It can carry more channels than the speakers have.
//!
//! Two interfaces used for the second way are not documented by Microsoft, though its own settings
//! pages and many programs rely on them: choosing the default output, and the output of a program.
#![allow(non_snake_case)] // the system's own names
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, AtomicU64};
use std::time::{Duration, Instant};
use sweetspot_core::layout::*;
use sweetspot_core::rack::standard;
use sweetspot_core::resample::Follower;
use wasapi::{DeviceEnumerator, Direction, SampleType, SessionState, StreamMode, WaveFormat};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Variant::VT_EMPTY;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::Threading::{AvSetMmThreadCharacteristicsW, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::System::WinRT::RoGetActivationFactory;
use windows_core::{interface, IUnknown, GUID, HRESULT, HSTRING, PCWSTR, PWSTR};

#[path = "ear.rs"]
mod ear;
#[path = "tap.rs"]
mod tap;
pub use tap::guard;

/// A program has taken the device in exclusive mode: nobody else can play on it.
const IN_USE: HRESULT = HRESULT(0x8889000Au32 as i32);
/// The device went away under us: unplugged, set to another format, or just taken in exclusive mode.
const GONE: HRESULT = HRESULT(0x88890004u32 as i32);
const RENDER: i32 = 0;
/// Console and multimedia. Calls keep their own device: nobody wants a film mix on a phone call.
const ROLES: [i32; 2] = [0, 1];

const POLICY_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn u1(&self) -> HRESULT;
    fn u2(&self) -> HRESULT;
    fn u3(&self) -> HRESULT;
    fn u4(&self) -> HRESULT;
    fn u5(&self) -> HRESULT;
    fn u6(&self) -> HRESULT;
    fn u7(&self) -> HRESULT;
    fn u8(&self) -> HRESULT;
    fn GetPropertyValue(&self, id: PCWSTR, effects: i32, key: *const PROPERTYKEY, value: *mut PROPVARIANT) -> HRESULT;
    fn SetPropertyValue(&self, id: PCWSTR, effects: i32, key: *const PROPERTYKEY, value: *const PROPVARIANT) -> HRESULT;
    fn SetDefaultEndpoint(&self, id: PCWSTR, role: i32) -> HRESULT;
}
/// "Allow applications to take exclusive control of this device", in the device's properties.
const EXCLUSIVE: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xb3f8fa53_0004_438e_9003_51a46e139bfc), pid: 3 };
/// Ticks or clears that box. True if that changed anything.
fn exclusive(id: &str, allow: bool) -> windows_core::Result<bool> {
    let w = HSTRING::from(id);
    // SAFETY: as for `set_default`; the values outlive the calls.
    unsafe {
        let p: IPolicyConfig = CoCreateInstance(&POLICY_CLIENT, None, CLSCTX_ALL)?;
        let mut v = PROPVARIANT::default();
        p.GetPropertyValue(PCWSTR(w.as_ptr()), 0, &EXCLUSIVE, &mut v).ok()?;
        // Never touched, it is empty, and that means yes.
        if (v.Anonymous.Anonymous.vt == VT_EMPTY || u32::try_from(&v).unwrap_or(1) != 0) == allow {
            return Ok(false);
        }
        p.SetPropertyValue(PCWSTR(w.as_ptr()), 0, &EXCLUSIVE, &PROPVARIANT::from(allow as u32)).ok()?;
    }
    Ok(true)
}
/// The devices whose box we cleared, on disk too: the person's choice must come back whatever happens.
struct Shut {
    ids: Vec<String>,
    /// Those already seen to, whoever had cleared the box.
    done: Vec<String>,
}
impl Shut {
    fn file() -> Option<PathBuf> {
        data("exclusive.txt")
    }
    fn load() -> Self {
        let ids = Self::file().and_then(|f| std::fs::read_to_string(f).ok()).map(|s| s.lines().map(String::from).collect()).unwrap_or_default();
        Shut { ids, done: Vec::new() }
    }
    fn save(&self) {
        let Some(f) = Self::file() else { return };
        if self.ids.is_empty() {
            let _ = std::fs::remove_file(f);
        } else {
            let _ = f.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(f, self.ids.iter().map(|i| format!("{i}\n")).collect::<String>());
        }
    }
    /// Only these devices are closed to exclusive use; the others get their box back.
    fn only(&mut self, want: &[&str]) -> windows_core::Result<()> {
        if self.done == want && self.ids.iter().all(|i| want.contains(&i.as_str())) {
            return Ok(());
        }
        let back: Vec<String> = self.ids.iter().filter(|i| !want.contains(&i.as_str())).cloned().collect();
        for id in back {
            // A device that is not there now keeps its place in the list, for the next time.
            if exclusive(&id, true).is_ok() {
                self.ids.retain(|i| *i != id);
            }
        }
        self.done = want.iter().map(|i| i.to_string()).collect();
        let mut out = Ok(());
        for id in want {
            match exclusive(id, false) {
                Ok(true) if !self.ids.iter().any(|i| i == id) => self.ids.push(id.to_string()),
                Ok(_) => {}
                Err(e) => out = Err(e),
            }
        }
        self.save();
        out
    }
}
macro_rules! app_policy {
    ($name:ident, $iid:literal) => {
        #[interface($iid)]
        unsafe trait $name: IUnknown {
            // The three methods every WinRT object starts with, then nineteen for phone calls and ringers.
            fn i1(&self) -> HRESULT;
            fn i2(&self) -> HRESULT;
            fn i3(&self) -> HRESULT;
            fn v1(&self) -> HRESULT;
            fn v2(&self) -> HRESULT;
            fn v3(&self) -> HRESULT;
            fn v4(&self) -> HRESULT;
            fn v5(&self) -> HRESULT;
            fn v6(&self) -> HRESULT;
            fn v7(&self) -> HRESULT;
            fn v8(&self) -> HRESULT;
            fn v9(&self) -> HRESULT;
            fn v10(&self) -> HRESULT;
            fn v11(&self) -> HRESULT;
            fn v12(&self) -> HRESULT;
            fn v13(&self) -> HRESULT;
            fn v14(&self) -> HRESULT;
            fn v15(&self) -> HRESULT;
            fn v16(&self) -> HRESULT;
            fn v17(&self) -> HRESULT;
            fn v18(&self) -> HRESULT;
            fn v19(&self) -> HRESULT;
            fn SetPersistedDefaultAudioEndpoint(&self, pid: u32, flow: i32, role: i32, id: *mut core::ffi::c_void) -> HRESULT;
        }
    };
}
app_policy!(IAppPolicy11, "ab3d4648-e242-459f-b02f-541c70306324"); // Windows 10 21H2 and later
app_policy!(IAppPolicy10, "2a59116d-6c4f-45e0-a74f-707e3fef9258");

fn set_default(id: &str) -> windows_core::Result<()> {
    let w = HSTRING::from(id);
    // SAFETY: the interface has had this shape since Windows 7; the string outlives the calls.
    unsafe {
        let p: IPolicyConfig = CoCreateInstance(&POLICY_CLIENT, None, CLSCTX_ALL)?;
        for r in ROLES {
            p.SetDefaultEndpoint(PCWSTR(w.as_ptr()), r).ok()?;
        }
    }
    Ok(())
}
/// Sends one process to a device; `None` lets it follow the default again.
fn send(pid: u32, id: Option<&str>) -> windows_core::Result<()> {
    let class = HSTRING::from("Windows.Media.Internal.AudioPolicyConfig");
    let h = id.map(|i| HSTRING::from(format!(r"\\?\SWD#MMDEVAPI#{i}#{{e6327cad-dcec-4949-ae8a-991e976a79d2}}"))).unwrap_or_default();
    // SAFETY: an HSTRING is one pointer, borrowed for the call.
    unsafe {
        let raw: *mut core::ffi::c_void = std::mem::transmute_copy(&h);
        let each = |f: &dyn Fn(i32) -> HRESULT| ROLES.iter().try_for_each(|r| f(*r).ok());
        match RoGetActivationFactory::<IAppPolicy11>(&class) {
            Ok(p) => each(&|r| p.SetPersistedDefaultAudioEndpoint(pid, RENDER, r, raw)),
            Err(_) => {
                let p = RoGetActivationFactory::<IAppPolicy10>(&class)?;
                each(&|r| p.SetPersistedDefaultAudioEndpoint(pid, RENDER, r, raw))
            }
        }
    }
}
/// Volume of an output as a gain, 0 when muted.
fn volume(id: &str) -> Option<f32> {
    let w = HSTRING::from(id);
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let v: IAudioEndpointVolume = e.GetDevice(PCWSTR(w.as_ptr())).ok()?.Activate(CLSCTX_ALL, None).ok()?;
        if v.GetMute().ok()?.as_bool() {
            return Some(0.0);
        }
        Some(10f32.powf(v.GetMasterVolumeLevel().ok()? / 20.0))
    }
}
/// Programs as the rules know them.
pub fn name_of(pid: u32) -> Option<String> {
    program(pid).map(|n| n.to_lowercase())
}
pub fn running() -> Vec<String> {
    tap::Family::now().0.keys().filter_map(|p| program(*p)).collect()
}
fn program(pid: u32) -> Option<String> {
    if pid == 0 {
        return None; // system sounds
    }
    let mut buf = [0u16; 1024];
    let mut n = buf.len() as u32;
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
    }
    let path = String::from_utf16_lossy(&buf[..n as usize]);
    let file = path.rsplit('\\').next()?;
    let name = file.strip_suffix(".exe").or_else(|| file.strip_suffix(".EXE")).unwrap_or(file);
    Some(name.to_string())
}

#[derive(Clone, PartialEq)]
struct Out {
    id: String,
    name: String,
    rate: u32,
    channels: usize,
    mask: u32,
    cable: bool,
}
fn outputs(e: &DeviceEnumerator) -> Vec<Out> {
    let Ok(all) = e.get_device_collection(Direction::Render) else { return Vec::new() };
    all.into_iter()
        .flatten()
        .filter_map(|d| {
            let f = d.get_iaudioclient().ok()?.get_mixformat().ok()?;
            let name = d.get_friendlyname().ok()?;
            let low = name.to_lowercase();
            let cable = low.contains("vb-audio") || low.contains("cable") || low.contains("virtual");
            Some(Out { id: d.get_id().ok()?, name, rate: f.get_samplespersec(), channels: f.get_nchannels() as usize, mask: f.get_dwchannelmask(), cable })
        })
        .collect()
}
/// Speaker of each channel, from the bits of the channel mask, which are in stream order.
fn positions(mask: u32, n: usize) -> Positions {
    const BITS: [Option<usize>; 18] = [
        Some(FL), Some(FR), Some(FC), Some(LFE), Some(BL), Some(BR), None, None, None, Some(SL), Some(SR), None, Some(TFL), None, Some(TFR), Some(TBL), None, Some(TBR),
    ];
    if mask.count_ones() as usize != n || n < 2 {
        return standard(n);
    }
    (0..18).filter(|b| mask >> b & 1 == 1).map(|b| BITS[b]).collect()
}

fn data(name: &str) -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Sweet Spot").join(name))
}

/// Remembers the output to give back, on disk too: if we are killed, the cable would stay the default
/// and the computer would seem mute. The next start puts it right.
struct Before {
    file: Option<PathBuf>,
    id: Option<String>,
}
impl Before {
    fn load() -> Self {
        let file = data("default-output.txt");
        let id = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        Before { file, id }
    }
    fn keep(&mut self, id: String) {
        if let Some(f) = &self.file {
            let _ = f.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(f, &id);
        }
        self.id = Some(id);
    }
    fn take(&mut self) -> Option<String> {
        if let Some(f) = &self.file {
            let _ = std::fs::remove_file(f);
        }
        self.id.take()
    }
}

/// What the output plays: the cable, or one source for each program.
pub struct Mix {
    rate: f64,
    from: Vec<(u32, Source)>,
}
pub struct Source {
    follower: Follower,
    rate: f64,
    /// When the last frame that was handed over was played, on the computer's clock, in microseconds.
    stamp: Arc<AtomicU64>,
}
/// The clock Windows stamps sound with, in microseconds.
fn clock() -> u64 {
    let (mut t, mut f) = (0i64, 1i64);
    // SAFETY: two numbers of ours.
    unsafe {
        let _ = QueryPerformanceCounter(&mut t);
        let _ = QueryPerformanceFrequency(&mut f);
    }
    (t as i128 * 1_000_000 / f as i128) as u64
}
/// The time of the last of `frames` frames whose first one was played at `info.timestamp`.
fn stamp(info: &wasapi::BufferInfo, frames: usize, rate: u32) -> u64 {
    let now = clock();
    let t = info.timestamp / 10 + frames as u64 * 1_000_000 / rate as u64;
    // Not every source has a clock.
    if info.flags.timestamp_error || t > now + 1_000_000 || t + 1_000_000 < now { now } else { t }
}
type Sources = Arc<Mutex<Mix>>;

struct Chain {
    out: Out,
    cap: Out,
    /// Without a cable: the programs we pick up.
    taps: Option<tap::Taps>,
    stop: Arc<AtomicBool>,
    gain: Arc<AtomicU32>,
    failed: Failed,
    threads: Vec<std::thread::JoinHandle<()>>,
}
impl Drop for Chain {
    fn drop(&mut self) {
        self.taps = None; // first of all, the programs get their volume back
        self.stop.store(true, Ordering::Relaxed);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}
type Res = Result<(), Box<dyn std::error::Error>>;
pub struct Fault {
    code: Option<HRESULT>,
    text: String,
}
type Failed = Arc<Mutex<Option<Fault>>>;
fn code(e: &(dyn std::error::Error + 'static)) -> Option<HRESULT> {
    match e.downcast_ref() {
        Some(wasapi::WasapiError::Windows(w)) => Some(w.code()),
        _ => None,
    }
}
/// Opens an output to play on. Also gives how many frames Windows takes at a time.
fn player(d: &Out) -> Result<(wasapi::AudioClient, usize), Box<dyn std::error::Error>> {
    let mut client = DeviceEnumerator::new()?.get_device(&d.id)?.get_iaudioclient()?;
    let f = WaveFormat::new(32, 32, SampleType::Float, d.rate as usize, d.channels, Some(d.mask));
    // Some devices work in steps shorter than the usual 10 ms. Then everything on them is quicker.
    if let Ok(p) = client.get_shared_mode_engine_period(&f) {
        let step = p.fundamental.max(1);
        let short = (d.rate * 3 / 1000).div_ceil(step) * step;
        let short = short.max(p.min);
        if short < p.default && client.initialize_shared_audio_stream(&f, wasapi::TimingMode::Events, short).is_ok() {
            return Ok((client, short as usize));
        }
        client = DeviceEnumerator::new()?.get_device(&d.id)?.get_iaudioclient()?;
    }
    client.initialize_client(&f, Direction::Render, StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 200_000 }, None)?;
    let period = client.get_device_period()?.0 as f64 * d.rate as f64 / 1e7;
    Ok((client, period.round() as usize))
}
/// Asked before touching any program: with the output taken there is nothing we could play.
fn taken(d: &Out) -> bool {
    player(d).is_err_and(|e| code(&*e) == Some(IN_USE))
}
fn thread(name: &str, stop: &Arc<AtomicBool>, failed: &Failed, f: impl FnOnce(&AtomicBool) -> Res + Send + 'static) -> Option<std::thread::JoinHandle<()>> {
    let (stop, failed) = (stop.clone(), failed.clone());
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                let mut task = 0;
                let _ = AvSetMmThreadCharacteristicsW(&HSTRING::from("Pro Audio"), &mut task);
            }
            if let Err(e) = f(&stop) {
                *lock(&failed) = Some(Fault { code: code(&*e), text: e.to_string() });
            }
        })
        .ok()
}
fn open(shared: &Shared, out: &Out, cap: &Out, direct: bool) -> Chain {
    let (n_in, n_out) = (cap.channels, out.channels);
    let host = shared.host(out.rate as f64, positions(cap.mask, n_in), positions(out.mask, n_out));
    let from: Sources = Arc::new(Mutex::new(Mix { rate: out.rate as f64, from: Vec::new() }));
    let (stop, failed, gain) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None)), Arc::new(AtomicU32::new(1f32.to_bits())));
    let mut threads = Vec::new();
    if !direct {
        let (tx, rx) = rtrb::RingBuffer::new(n_in * 48000);
        let follower = Follower::new(rx, n_in, cap.rate as f64, out.rate as f64, cap.rate as usize / 40); // at most 25 ms in reserve
        let stamp = Arc::new(AtomicU64::new(0));
        lock(&from).from.push((0, Source { follower, rate: cap.rate as f64, stamp: stamp.clone() }));
        let c = cap.clone();
        threads.extend(thread("sweet-spot-in", &stop, &failed, move |s| listen(&c, tx, &stamp, s)));
    }
    let (o, g, f) = (out.clone(), gain.clone(), from.clone());
    let ear = direct.then(|| Arc::new(ear::Ear::new()));
    if let Some(e) = ear.clone() {
        // Without it the delay is an estimate: no reason to stop the sound.
        let (d, lost) = (out.clone(), Arc::new(Mutex::new(None)));
        threads.extend(thread("sweet-spot-ear", &stop, &lost, move |s| ear::listen(&e, &d, s)));
    }
    threads.extend(thread("sweet-spot-out", &stop, &failed, move |s| speak(&o, host, &f, &g, ear.as_deref(), s)));
    Chain { out: out.clone(), cap: cap.clone(), taps: direct.then(|| tap::Taps::new(cap, from)), stop, gain, failed, threads }
}
fn listen(d: &Out, mut tx: rtrb::Producer<f32>, when: &AtomicU64, stop: &AtomicBool) -> Res {
    let mut client = DeviceEnumerator::new()?.get_device(&d.id)?.get_iaudioclient()?;
    let f = WaveFormat::new(32, 32, SampleType::Float, d.rate as usize, d.channels, Some(d.mask));
    client.initialize_client(&f, Direction::Capture, StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 1_000_000 }, None)?;
    let event = client.set_get_eventhandle()?;
    let capture = client.get_audiocaptureclient()?;
    let mut buf = vec![0u8; client.get_buffer_size()? as usize * f.get_blockalign() as usize];
    client.start_stream()?;
    while !stop.load(Ordering::Relaxed) {
        // Nothing arrives while nothing plays, so waiting in vain is normal.
        let _ = event.wait_for_event(100);
        while capture.get_next_packet_size()?.unwrap_or(0) > 0 {
            let (frames, info) = capture.read_from_device(&mut buf)?;
            let x = &buf[..frames as usize * f.get_blockalign() as usize];
            if tx.slots() * 4 >= x.len() {
                for v in x.chunks_exact(4) {
                    let _ = tx.push(f32::from_le_bytes([v[0], v[1], v[2], v[3]]));
                }
                when.store(stamp(&info, frames as usize, d.rate), Ordering::Relaxed);
            }
        }
    }
    Ok(client.stop_stream()?)
}
/// Windows keeps the sound of a single program for about this long before it stamps it, in milliseconds.
/// Measured with `probe delay` against the original in the same mix.
const HAND: f64 = 12.0;
fn speak(d: &Out, mut host: Host, from: &Mutex<Mix>, gain: &AtomicU32, ear: Option<&ear::Ear>, stop: &AtomicBool) -> Res {
    let (client, period) = player(d)?;
    let event = client.set_get_eventhandle()?;
    let render = client.get_audiorenderclient()?;
    let (n_in, n_out) = host.channels();
    let room = client.get_buffer_size()? as usize;
    let (mut x, mut one, mut y, mut raw) = (vec![0.0f32; (room + 256) * n_in], vec![0.0f32; (room + 256) * n_in], vec![0.0f32; room * n_out], Vec::with_capacity(room * n_out * 4));
    let mut g = f32::from_bits(gain.load(Ordering::Relaxed));
    // Windows takes one period at a time, and asks for the next one right after. One in the queue is
    // enough for who answers in time; who does not gets more.
    let period = period.clamp(1, room);
    let most = (period * 3).max(d.rate as usize / 50).min(room);
    let mut queue = if period * 200 > d.rate as usize { period } else { (period * 2).min(most) };
    // The device's clock stops when it has nothing to play, the computer's does not: a step between the
    // two is a hole in the sound.
    let meter = client.get_audioclock()?;
    let speed = meter.get_frequency()? as f64;
    let mut behind = f64::INFINITY;
    let mut hush = 0;
    let times = std::env::var_os("SWEETSPOT_TIMES").is_some();
    let (mut sent, mut told) = (0u64, std::time::Instant::now());
    client.start_stream()?;
    while !stop.load(Ordering::Relaxed) {
        let pad = client.get_current_padding()? as usize;
        let (at, when) = meter.get_position()?;
        let now = when as f64 / 1e7 - at as f64 / speed;
        if at > 0 {
            if now > behind + period as f64 * 0.7 / d.rate as f64 {
                // The longer queue is filled with silence, not with sound we do not have yet.
                hush = (queue + period).min(most) - queue;
                queue += hush;
                host.trouble.1 += 1;
                behind = now;
            }
            // Follows the drift of the clocks, and the smallest of the readings.
            behind = behind.min(now) + 1e-6;
        }
        if hush > 0 {
            let n = hush.min(room - pad);
            render.write_to_device(&vec![0; n * n_out * 4], None)?;
            sent += n as u64;
            hush = 0;
        }
        let pad = client.get_current_padding()? as usize;
        let frames = queue.saturating_sub(pad);
        if frames > 0 {
            let want = host.wants(frames);
            let (x, one) = (&mut x[..want * n_in], &mut one[..want * n_in]);
            x.fill(0.0);
            let (now, mut worst, mut gaps) = (clock(), 0.0f64, 0);
            for (_, s) in &mut lock(from).from {
                let age = now.saturating_sub(s.stamp.load(Ordering::Relaxed)) as f64 / 1000.0;
                if age < 200.0 {
                    worst = worst.max(age + s.follower.waiting() / s.rate * 1000.0);
                }
                s.follower.read(one);
                gaps += s.follower.gaps;
                x.iter_mut().zip(&*one).for_each(|(x, v)| *x += v);
            }
            (host.trouble.0, host.trouble.2) = (gaps, queue as u32);
            if times && worst > 0.0 && told.elapsed().as_millis() > 1500 {
                told = std::time::Instant::now();
                let (at, when) = meter.get_position()?;
                let ahead = (sent as f64 / d.rate as f64 - at as f64 / speed) * 1000.0;
                for (_, s) in &lock(from).from {
                    let age = clock().saturating_sub(s.stamp.load(Ordering::Relaxed)) as f64 / 1000.0;
                    eprintln!("times: rate {} period {period} queue {queue} pad {pad} write {frames} | ahead {ahead:.1}, read {:.1} ago | age {age:.1} waiting {:.1} worst {worst:.1} | stream latency {:?}", d.rate, clock() as f64 / 1000.0 - when as f64 / 1e4, s.follower.waiting() / s.rate * 1000.0, client.get_stream_latency().ok());
                }
            }
            // When the device will play what we write now. Until we have heard ourselves, a guess: at the next period.
            let (at, when) = meter.get_position()?;
            let zero = when as f64 / 10.0 - at as f64 / speed * 1e6;
            let way = match ear.and_then(|e| e.off()) {
                Some(off) if at > 0 => (zero - clock() as f64) / 1000.0 + sent as f64 / d.rate as f64 * 1000.0 + off,
                _ => HAND + (pad + period) as f64 / d.rate as f64 * 1000.0,
            };
            host.outside((worst > 0.0).then_some(worst + way));
            host.push(x);
            let y = &mut y[..frames * n_out];
            host.pull(y);
            if let Some(e) = ear.filter(|_| at > 0) {
                e.wrote(sent, zero, y, n_out, d.rate);
            }
            let to = f32::from_bits(gain.load(Ordering::Relaxed));
            let step = (to - g) / frames as f32;
            raw.clear();
            for f in y.chunks_exact(n_out) {
                g += step;
                for v in f {
                    raw.extend_from_slice(&(v * g).to_le_bytes());
                }
            }
            g = to;
            render.write_to_device(&raw, None)?;
            sent += frames as u64;
        }
        event.wait_for_event(1000)?;
    }
    Ok(client.stop_stream()?)
}

struct Programs {
    seen: BTreeMap<String, String>,
    /// Processes we sent elsewhere.
    moved: BTreeSet<u32>,
    moved_to: String,
    /// Windows remembers a program's output even after it ends: these still have one from us.
    kept: BTreeSet<String>,
}
impl Programs {
    fn load() -> Self {
        let kept = data("programs.txt").and_then(|f| std::fs::read_to_string(f).ok()).map(|s| s.lines().map(String::from).collect()).unwrap_or_default();
        Programs { seen: BTreeMap::new(), moved: BTreeSet::new(), moved_to: String::new(), kept }
    }
    fn keep(&mut self, app: &str, yes: bool) {
        let changed = if yes { self.kept.insert(app.into()) } else { self.kept.remove(app) };
        if let Some(f) = data("programs.txt").filter(|_| changed) {
            let _ = f.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(f, self.kept.iter().map(|a| format!("{a}\n")).collect::<String>());
        }
    }
    /// (process, program, playing)
    fn list(&mut self, e: &DeviceEnumerator) -> Vec<(u32, String, bool)> {
        let me = std::process::id();
        let mut all: BTreeMap<u32, bool> = BTreeMap::new();
        if let Ok(devices) = e.get_device_collection(Direction::Render) {
            for d in devices.into_iter().flatten() {
                let Ok(s) = d.get_iaudiosessionmanager().and_then(|m| m.get_audiosessionenumerator()) else { continue };
                for i in 0..s.get_count().unwrap_or(0) {
                    let Ok(c) = s.get_session(i) else { continue };
                    let (Ok(pid), Ok(state)) = (c.get_process_id(), c.get_state()) else { continue };
                    if pid != me {
                        *all.entry(pid).or_default() |= state == SessionState::Active;
                    }
                }
            }
        }
        all.into_iter().filter_map(|(pid, on)| Some((pid, program(pid)?, on))).collect()
    }
    fn sort(&mut self, list: &[(u32, String, bool)], rules: &Rules, to: &str) -> Option<Problem> {
        if self.moved_to != to {
            self.moved.clear(); // send them again, to the new device
            self.moved_to = to.into();
        }
        let mut problem = None;
        for (pid, app, _) in list {
            let out = !rules.treats(&app.to_lowercase());
            if out == self.moved.contains(pid) && (out || !self.kept.contains(app)) {
                continue;
            }
            match send(*pid, out.then_some(to)) {
                Ok(()) => {
                    if out { self.moved.insert(*pid) } else { self.moved.remove(pid) };
                    self.keep(app, out);
                }
                Err(e) => problem = Some(Problem::Apps(format!("{app}: {e}"))),
            }
        }
        self.moved.retain(|p| list.iter().any(|(q, ..)| q == p));
        problem
    }
    fn release(&mut self) {
        for p in std::mem::take(&mut self.moved) {
            if let (Ok(()), Some(app)) = (send(p, None), program(p)) {
                self.keep(&app, false);
            }
        }
    }
}

pub fn run(shared: Arc<Shared>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let mut before = Before::load();
    let mut chain: Option<Chain> = None;
    let mut programs = Programs::load();
    let mut wait = Instant::now();
    let mut failure: Option<Problem> = None;
    let e = loop {
        match DeviceEnumerator::new() {
            Ok(e) => break e,
            Err(e) => *lock(&shared.snap) = Snapshot { problem: Some(Problem::Service(e.to_string())), ..Default::default() },
        }
        if shared.quitting() {
            return;
        }
        std::thread::sleep(Duration::from_millis(500));
    };
    if !shared.setup().on {
        if let Some(id) = before.take() {
            let _ = set_default(&id); // left over from a run that did not end well
        }
    }
    tap::restore(); // the same, for programs left turned down
    let mut shut = Shut::load();
    let mut refusal = None;
    loop {
        let quit = shared.quitting();
        let mut setup = shared.setup();
        setup.on &= !quit;
        let outs = outputs(&e);
        let default = e.get_default_device(Direction::Render).and_then(|d| d.get_id()).unwrap_or_default();
        let by = |id: &str| outs.iter().find(|d| d.id == id);
        let mut problem = None;
        let list = programs.list(&e);
        // The chosen source if it is there and is not the output, otherwise the programs one by one.
        let cable = setup.capture.as_deref().filter(|c| Some(*c) != setup.output.as_deref()).and_then(by).filter(|_| outs.len() > 1);
        if setup.on && cable.is_none() {
            // Whatever the cable needed is undone, and stays so.
            if chain.as_ref().is_some_and(|c| c.taps.is_none()) {
                chain = None;
            }
            programs.sort(&list, &Rules::default(), "");
            if let Some(id) = before.take() {
                let _ = set_default(&id);
                continue;
            }
        }
        let direct = cable.is_none();
        if !(setup.on && setup.share) && !(shut.ids.is_empty() && shut.done.is_empty()) {
            let _ = shut.only(&[]);
            refusal = None;
        }
        let cap = cable.or_else(|| by(&default));
        let system = if !direct && cap.is_some_and(|c| c.id == default) { before.id.clone() } else { Some(default.clone()) };
        if setup.on {
            let Some(cap) = cap else {
                (chain, problem) = (None, Some(Problem::Output));
                shared.unplug();
                programs.release();
                if let Some(id) = before.take() {
                    let _ = set_default(&id);
                }
                report(&shared, &outs, &list, &mut programs, system, &chain, problem);
                std::thread::sleep(Duration::from_millis(300));
                continue;
            };
            // A default chosen while we run is a request to play there.
            if !direct && default != cap.id && !default.is_empty() && before.id.as_ref() != Some(&default) {
                before.keep(default.clone());
            }
            let ok = |d: &&Out| direct || d.id != cap.id;
            let out = setup.output.as_deref().and_then(by).filter(ok).or(direct.then_some(cap)).or_else(|| before.id.as_deref().and_then(by).filter(ok)).or_else(|| outs.iter().find(|d| d.id != cap.id && !d.cable)).or_else(|| outs.iter().find(ok));
            if let Some(out) = out {
                if setup.share {
                    let mut want = vec![out.id.as_str(), cap.id.as_str()];
                    want.dedup();
                    if shut.done != want {
                        tap::watch_over(); // should we be killed
                        refusal = shut.only(&want).err().map(|e| Problem::Service(format!("exclusive mode: {e}")));
                    }
                }
                if let Some(f) = chain.as_ref().and_then(|c| lock(&c.failed).take()) {
                    chain = None;
                    // When the device is gone, opening it again tells what happened.
                    failure = (f.code != Some(GONE)).then_some(Problem::Service(f.text));
                    wait = Instant::now() + Duration::from_secs(1); // a device in trouble gets a moment
                }
                if chain.as_ref().is_none_or(|c| c.out != *out || c.cap != *cap || c.taps.is_some() != direct) && Instant::now() >= wait {
                    drop(chain.take()); // the old threads must let go of the devices first
                    if let Some(d) = [Some(out), cable].into_iter().flatten().find(|d| taken(d)) {
                        shared.unplug();
                        failure = Some(Problem::Busy(tap::holder(&d.id)));
                    } else {
                        failure = failure.filter(|f| !matches!(f, Problem::Busy(_)));
                        chain = Some(open(&shared, out, cap, direct));
                    }
                    wait = Instant::now() + Duration::from_secs(1);
                } else if chain.is_some() && Instant::now() >= wait {
                    failure = None;
                }
                problem = failure.clone();
                if !direct && default != cap.id {
                    if let Err(e) = set_default(&cap.id) {
                        problem = Some(Problem::Service(format!("default output: {e}")));
                    }
                }
                if let Some(c) = &mut chain {
                    // The volume keys move the device the programs play to. Ours follows, unless it is the same.
                    let g = if out.id == cap.id { 1.0 } else { volume(&cap.id).unwrap_or(1.0) };
                    c.gain.store(g.to_bits(), Ordering::Relaxed);
                    problem = c.taps.as_mut().and_then(|t| t.follow(&setup.rules)).or(problem);
                }
                if !direct {
                    problem = programs.sort(&list, &setup.rules, &out.id).or(problem);
                }
                problem = problem.or_else(|| refusal.clone());
            } else {
                chain = None;
                shared.unplug();
                problem = Some(Problem::Output);
            }
        } else {
            if chain.take().is_some() {
                shared.unplug();
            }
            programs.release();
            failure = None;
            if let Some(id) = before.take() {
                let _ = set_default(&id);
            }
        }
        *lock(&shared.treated) = list.iter().filter(|(_, n, _)| chain.is_some() && setup.rules.treats(&n.to_lowercase())).map(|(p, n, _)| (*p, n.clone())).collect();
        report(&shared, &outs, &list, &mut programs, system, &chain, problem);
        if quit {
            return;
        }
        std::thread::park_timeout(Duration::from_millis(200)); // sooner if a program wants to play
    }
}
fn report(shared: &Shared, outs: &[Out], list: &[(u32, String, bool)], programs: &mut Programs, system: Option<String>, chain: &Option<Chain>, problem: Option<Problem>) {
    for (_, name, _) in list {
        programs.seen.entry(name.to_lowercase()).or_insert_with(|| name.clone());
    }
    let apps = programs.seen.iter().map(|(id, name)| App { id: id.clone(), name: name.clone(), playing: list.iter().any(|(_, n, on)| *on && n.to_lowercase() == *id) }).collect();
    let devices = outs.iter().map(|d| Device { id: d.id.clone(), name: d.name.clone(), channels: d.channels, default: Some(&d.id) == system.as_ref(), cable: d.cable }).collect();
    *lock(&shared.snap) = Snapshot { devices, apps, running: chain.is_some(), output: chain.as_ref().map(|c| c.out.id.clone()), capture: chain.as_ref().filter(|c| c.taps.is_none()).map(|c| c.cap.id.clone()), problem };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masks_name_the_speakers() {
        assert_eq!(positions(0x3f, 6), [FL, FR, FC, LFE, BL, BR].map(Some).to_vec());
        assert_eq!(positions(0x60f, 6), [FL, FR, FC, LFE, SL, SR].map(Some).to_vec());
        assert_eq!(positions(0x2d63f, 12)[8..], [TFL, TFR, TBL, TBR].map(Some));
        assert_eq!(positions(0, 2), [FL, FR].map(Some).to_vec());
    }
}
