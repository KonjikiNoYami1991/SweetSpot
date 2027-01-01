//! Windows without a cable. Windows can hand us the sound of a single program, but only after that
//! program's own volume: mute it and there is nothing to pick up. So a program is not muted. It is
//! turned down by 80 dB, too low to hear, and we turn what we pick up back up by as much. The sound
//! travels as 32-bit floating point numbers, so nothing is lost on the way.
//!
//! The volume we touch is the one of the channels, not the slider in the volume mixer.
//!
//! Two dangers, and what stands against them. Sound that was not turned down must never be turned up:
//! see `Gate`. And no program may stay silent, whether we are killed, or it ends while it is down and
//! Windows remembers that volume for the next time: see `restore`, `guard` and `Taps::ended`.
use super::*;
use std::collections::HashMap;
use std::sync::OnceLock;
use wasapi::AudioClient;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Media::Audio::{
    eRender, AudioSessionStateActive, AudioSessionStateExpired, IAudioSessionControl, IAudioSessionControl2, IAudioSessionManager2, IAudioSessionNotification, IAudioSessionNotification_Impl, IChannelAudioVolume,
    DEVICE_STATE_ACTIVE,
};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
use windows::Win32::System::Threading::{GetProcessTimes, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE};
use windows::Win32::System::Registry::*;
use windows_core::{implement, Interface, Ref};

const QUIET: f32 = 1e-4;
/// A program that is turned down cannot be louder than this. 4 is 12 dB above full scale.
const LOUD: f32 = QUIET * 4.0;
/// Anything above this is sound, even from a program that is turned down.
const FAINT: f32 = 1e-7;
/// How long to wait after a change of volume before trusting what comes in, in ms.
const SETTLE: u64 = 40;

fn now() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

fn up(v: f32) -> f32 {
    let x = v / QUIET;
    if x > 0.999 { 1.0 } else { x }
}
/// Turns a session down, or back up. The volumes themselves say which of the two it is, so a session
/// can be put right by someone who knows nothing about it. True if there was something to do.
fn turn(v: &IChannelAudioVolume, down: bool) -> windows_core::Result<bool> {
    // SAFETY: plain calls on an interface we hold.
    unsafe {
        let mut x = vec![0.0f32; v.GetChannelCount()? as usize];
        v.GetAllVolumes(&mut x)?;
        let top = x.iter().fold(0.0f32, |a, b| a.max(*b));
        let is_down = top <= QUIET * 1.01;
        if top == 0.0 || is_down == down {
            return Ok(false);
        }
        for c in &mut x {
            *c = if down { *c * QUIET } else { up(*c) };
        }
        v.SetAllVolumes(&x, std::ptr::null())?;
    }
    Ok(true)
}

fn is_down(v: &IChannelAudioVolume) -> bool {
    // SAFETY: plain calls on an interface we hold.
    unsafe {
        let mut x = vec![0.0f32; v.GetChannelCount().unwrap_or(0) as usize];
        v.GetAllVolumes(&mut x).is_ok() && x.iter().any(|v| *v > 0.0) && x.iter().all(|v| *v <= QUIET * 1.01)
    }
}

struct Session {
    pid: u32,
    control: IAudioSessionControl,
    device: String,
    volume: IChannelAudioVolume,
}
impl Session {
    fn peak(&self) -> f32 {
        // SAFETY: plain call on an interface we hold.
        // Windows measures a session before or after its volume: either way it is above zero.
        self.control.cast::<IAudioMeterInformation>().and_then(|m| unsafe { m.GetPeakValue() }).unwrap_or(0.0)
    }
    /// Different for each session there has ever been.
    fn name(&self) -> String {
        // SAFETY: as above; the string is freed after it is copied.
        unsafe {
            let Ok(p) = self.control.cast::<IAudioSessionControl2>().and_then(|c| c.GetSessionInstanceIdentifier()) else { return String::new() };
            let s = p.to_string().unwrap_or_default();
            windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _));
            s
        }
    }
}
fn session(c: &IAudioSessionControl, device: &str) -> Option<Session> {
    // SAFETY: as above.
    unsafe {
        let state = c.GetState().ok()?;
        let pid = c.cast::<IAudioSessionControl2>().ok()?.GetProcessId().ok()?;
        (state != AudioSessionStateExpired && pid != 0).then_some(Session { pid, control: c.clone(), device: device.into(), volume: c.cast().ok()? })
    }
}
fn managers() -> Vec<(String, IAudioSessionManager2)> {
    let get = || -> windows_core::Result<Vec<_>> {
        // SAFETY: as above; the string Windows gives us is freed after it is copied.
        unsafe {
            let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let all = e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            let one = |i| -> windows_core::Result<(String, IAudioSessionManager2)> {
                let d = all.Item(i)?;
                let id = d.GetId()?;
                let name = id.to_string().unwrap_or_default();
                windows::Win32::System::Com::CoTaskMemFree(Some(id.0 as _));
                Ok((name, d.Activate(CLSCTX_ALL, None)?))
            };
            Ok((0..all.GetCount()?).filter_map(|i| one(i).ok()).collect())
        }
    };
    get().unwrap_or_default()
}
fn sessions(from: &[(String, IAudioSessionManager2)]) -> Vec<Session> {
    let mut out = Vec::new();
    for (id, m) in from {
        // SAFETY: as above.
        unsafe {
            let Ok(l) = m.GetSessionEnumerator() else { continue };
            out.extend((0..l.GetCount().unwrap_or(0)).filter_map(|i| session(&l.GetSession(i).ok()?, id)));
        }
    }
    out
}
/// The program that plays on a device in exclusive mode. Windows does not say which one it is, so
/// there is an answer only if a single program is playing there.
pub fn holder(device: &str) -> String {
    let me = std::process::id();
    // SAFETY: as above.
    let playing = |s: &Session| s.device == device && s.pid != me && matches!(unsafe { s.control.GetState() }, Ok(x) if x == AudioSessionStateActive);
    let names: BTreeSet<String> = sessions(&managers()).iter().filter(|s| playing(s)).filter_map(|s| program(s.pid)).collect();
    if names.len() == 1 { names.into_iter().next().unwrap_or_default() } else { String::new() }
}
/// Gives every program its volume back, whoever took it: those that are running, and those that
/// Windows would start with the volume they had.
pub fn restore() {
    for s in sessions(&managers()) {
        let _ = turn(&s.volume, false);
    }
    forget();
    at_next_login(false);
}
/// Windows writes the volumes of a program that ended in the registry. The place is not documented,
/// so nothing is changed that does not look exactly like our own work.
fn forget() {
    let store = HSTRING::from(r"Software\Microsoft\Internet Explorer\LowRegistry\Audio\PolicyConfig\PropertyStore");
    // SAFETY: the buffers are as long as we say, the keys are closed once.
    unsafe {
        let mut root = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &store, None, KEY_READ, &mut root).is_err() {
            return;
        }
        for i in 0.. {
            let mut name = [0u16; 256];
            let mut n = name.len() as u32;
            if RegEnumKeyExW(root, i, Some(PWSTR(name.as_mut_ptr())), &mut n, None, None, None, None).is_err() {
                break;
            }
            let path = HSTRING::from(format!(r"{}\{{219ED5A0-9CBF-4F3A-B927-37C9E5C5F14F}}", String::from_utf16_lossy(&name[..n as usize])));
            let mut key = HKEY::default();
            if RegOpenKeyExW(root, &path, None, KEY_READ | KEY_SET_VALUE, &mut key).is_err() {
                continue;
            }
            let value = HSTRING::from("4");
            let (mut b, mut kind) = ([0u8; 256], REG_VALUE_TYPE::default());
            let mut len = b.len() as u32;
            if RegQueryValueExW(key, &value, None, Some(&mut kind), Some(b.as_mut_ptr()), Some(&mut len)).is_ok() && remembered(&mut b[..len as usize]) {
                let _ = RegSetValueExW(key, &value, None, kind, Some(&b[..len as usize]));
            }
            let _ = RegCloseKey(key);
        }
        let _ = RegCloseKey(root);
    }
}
/// A list of numbers, one for each channel, after 24 bytes that say so. True if it was ours, and now is not.
fn remembered(b: &mut [u8]) -> bool {
    if b.len() < 28 || b.len() % 4 != 0 || b[..2] != [4, 0x20] {
        return false;
    }
    let mut x: Vec<f32> = b[24..].chunks_exact(4).map(|v| f32::from_le_bytes([v[0], v[1], v[2], v[3]])).collect();
    let top = x.iter().fold(0.0f32, |a, v| a.max(*v));
    if x.iter().any(|v| !v.is_finite() || *v < 0.0) || top == 0.0 || top > QUIET * 1.01 {
        return false;
    }
    x.iter_mut().for_each(|v| *v = up(*v));
    b[24..].chunks_exact_mut(4).zip(x).for_each(|(b, v)| b.copy_from_slice(&v.to_le_bytes()));
    true
}
/// The computer may be switched off with programs turned down. Then Windows runs us once at the next
/// login, to put them right.
fn at_next_login(yes: bool) {
    let key = HSTRING::from(r"Software\Microsoft\Windows\CurrentVersion\RunOnce");
    let name = HSTRING::from("Sweet Spot volumes");
    let Ok(exe) = std::env::current_exe() else { return };
    let line: Vec<u16> = format!("\"{}\" --restore\0", exe.display()).encode_utf16().collect();
    // SAFETY: the text ends with a zero, and its length is in bytes.
    unsafe {
        let _ = if yes { RegSetKeyValueW(HKEY_CURRENT_USER, &key, &name, REG_SZ.0, Some(line.as_ptr().cast()), line.len() as u32 * 2) } else { RegDeleteKeyValueW(HKEY_CURRENT_USER, &key, &name) };
    }
}

/// On the command line, `--restore`: put the programs right. `--guard PID`: do it when that process
/// ends, however it ends. True if this was such a run, and there is nothing else to do.
pub fn guard() -> bool {
    if std::env::args().any(|a| a == "--restore") {
        // SAFETY: a plain call.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        restore();
        let _ = Shut::load().only(&[]);
        return true;
    }
    let mut a = std::env::args().skip_while(|a| a != "--guard").skip(1);
    let Some(pid) = a.next().and_then(|p| p.parse().ok()) else { return false };
    // SAFETY: the handle is closed once.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(h, INFINITE);
            let _ = CloseHandle(h);
        }
    }
    restore();
    let _ = Shut::load().only(&[]);
    true
}
/// Has everything put right even if we are killed or the computer is switched off.
pub fn watch_over() {
    post_guard();
    at_next_login(true);
}
fn post_guard() {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).args(["--guard", &std::process::id().to_string()]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).creation_flags(NO_WINDOW).spawn();
        }
    });
}

/// Who started whom.
pub struct Family(pub HashMap<u32, u32>);
impl Family {
    pub fn now() -> Self {
        let mut up = HashMap::new();
        // SAFETY: the structure says its own size, the handle is closed once.
        unsafe {
            if let Ok(h) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
                let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
                let mut ok = Process32FirstW(h, &mut e).is_ok();
                while ok {
                    up.insert(e.th32ProcessID, e.th32ParentProcessID);
                    ok = Process32NextW(h, &mut e).is_ok();
                }
                let _ = CloseHandle(h);
            }
        }
        Family(up)
    }
    /// Parent, grandparent and so on. Numbers are used again: a parent younger than its child is a stranger.
    fn above(&self, pid: u32) -> Vec<u32> {
        let mut out = Vec::new();
        let (mut p, mut age) = (pid, born(pid));
        while let Some(&q) = self.0.get(&p).filter(|q| **q != 0 && self.0.contains_key(q)) {
            let b = born(q);
            if out.contains(&q) || q == pid || matches!((b, age), (Some(b), Some(a)) if b > a) {
                break;
            }
            out.push(q);
            (p, age) = (q, b.or(age));
        }
        out
    }
}
fn born(pid: u32) -> Option<u64> {
    // SAFETY: the handle is closed once.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut t = [FILETIME::default(); 4];
        let [a, b, c, d] = &mut t;
        let r = GetProcessTimes(h, a, b, c, d);
        let _ = CloseHandle(h);
        r.ok()?;
        Some((t[0].dwHighDateTime as u64) << 32 | t[0].dwLowDateTime as u64)
    }
}

/// What to pick up. Windows gives a program together with all those it started, so a program can only
/// be picked up if all of its offspring is wanted too, and if we are not among them: we would hear
/// ourselves. `playing` are the processes with a session, `wanted` those to treat, `above` their
/// ancestors, `mine` our own. Returns process to pick up -> processes that come with it.
fn plan(playing: &[u32], wanted: &BTreeSet<u32>, above: &HashMap<u32, Vec<u32>>, mine: &[u32]) -> BTreeMap<u32, Vec<u32>> {
    let under = |p: u32, q: u32| above.get(&q).is_some_and(|a| a.contains(&p));
    let mut ok: BTreeSet<u32> = wanted.iter().copied().filter(|p| !mine.contains(p)).collect();
    loop {
        let bad: Vec<u32> = ok.iter().copied().filter(|p| playing.iter().any(|q| !ok.contains(q) && under(*p, *q))).collect();
        if bad.is_empty() {
            break;
        }
        ok.retain(|p| !bad.contains(p));
    }
    let tops = ok.iter().copied().filter(|p| !ok.iter().any(|q| under(*q, *p)));
    tops.map(|p| (p, ok.iter().copied().filter(|q| *q == p || under(p, *q)).collect())).collect()
}

/// Decides when what comes in may be turned up. A program can open a new session at any time, and that
/// one starts at full volume: turned up by 80 dB it would be a blast. So nothing passes until every
/// session is known to be down, for a moment after each change, and whenever the sound is louder than
/// a session that is down could be. What passes is 2 ms old, so that the last check sees ahead.
struct Gate {
    open: AtomicBool,
    after: AtomicU64,
    ready: AtomicBool,
    /// The program has played something. Until then we leave it alone: a program that records the
    /// computer's sound looks like one that plays, and turning it down would spoil the recording.
    heard: AtomicBool,
    /// When sound last came in, and when it last went on to the output.
    came: AtomicU64,
    went: AtomicU64,
}
impl Gate {
    fn changed(&self) {
        self.after.fetch_max(now() + SETTLE, Ordering::SeqCst);
    }
}
/// The part of the gate that looks at the sound.
struct Valve {
    old: Vec<f32>,
    /// Samples to hold back.
    keep: usize,
    hot: Option<u64>,
    passing: bool,
}
impl Valve {
    /// Takes a packet, gives what was held back and all of the packet but its end.
    fn pass(&mut self, new: &[f32], n: usize, trusted: bool, t: u64, mut out: impl FnMut(f32)) {
        if new.iter().any(|v| v.abs() > LOUD) {
            self.hot = Some(t);
        }
        let pass = trusted && self.hot.is_none_or(|h| t > h + SETTLE);
        self.old.extend_from_slice(new);
        let ready = self.old.len().saturating_sub(self.keep) / n * n;
        let frames = (ready / n).max(1) as f32;
        for (i, f) in self.old[..ready].chunks_exact(n).enumerate() {
            let g = match (pass, self.passing) {
                (false, _) => 0.0,
                (true, true) => 1.0 / QUIET,
                (true, false) => i as f32 / frames / QUIET,
            };
            f.iter().for_each(|v| out(v * g));
        }
        self.passing = pass;
        self.old.drain(..ready);
    }
}

struct Tap {
    gate: Arc<Gate>,
    stop: Arc<AtomicBool>,
    failed: Failed,
    thread: Option<std::thread::JoinHandle<()>>,
    with: Vec<u32>,
    /// When Windows said that the program was making sound, if that sound has not come in yet.
    owed: Option<u64>,
    deaf: bool,
    /// It had been heard, the last time we looked.
    known: bool,
}
impl Drop for Tap {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
fn pick_up(pid: u32, d: &Out, gate: &Gate, mut tx: rtrb::Producer<f32>, when: &AtomicU64, wake: &std::thread::Thread, stop: &AtomicBool) -> Res {
    let n = d.channels;
    // `true` is this process and those it started. The other mode is everything but them.
    let mut client = AudioClient::new_application_loopback_client(pid, true).join()?;
    let f = WaveFormat::new(32, 32, SampleType::Float, d.rate as usize, n, Some(d.mask));
    client.initialize_client(&f, Direction::Capture, StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 200_000 }, None)?;
    let event = client.set_get_eventhandle()?;
    let capture = client.get_audiocaptureclient()?;
    let align = f.get_blockalign() as usize;
    // This kind of client does not know the size of its own buffer.
    let mut buf = vec![0u8; d.rate as usize * align];
    let mut x = Vec::with_capacity(d.rate as usize / 10 * n);
    let mut valve = Valve { old: Vec::with_capacity(d.rate as usize / 10 * n), keep: d.rate as usize / 500 * n, hot: None, passing: false };
    client.start_stream()?;
    gate.ready.store(true, Ordering::SeqCst);
    while !stop.load(Ordering::Relaxed) {
        let _ = event.wait_for_event(100);
        while capture.get_next_packet_size()?.unwrap_or(0) > 0 {
            let (frames, info) = capture.read_from_device(&mut buf)?;
            x.clear();
            x.extend(buf[..frames as usize * align].chunks_exact(4).map(|v| if info.flags.silent { 0.0 } else { f32::from_le_bytes([v[0], v[1], v[2], v[3]]) }));
            let t = now();
            let sound = x.iter().any(|v| v.abs() > FAINT);
            if sound {
                gate.came.store(t, Ordering::Relaxed);
                if !gate.heard.swap(true, Ordering::SeqCst) {
                    wake.unpark();
                }
            }
            let trusted = gate.open.load(Ordering::SeqCst) && t >= gate.after.load(Ordering::SeqCst);
            let room = tx.slots() >= valve.old.len() + x.len();
            valve.pass(&x, n, trusted, t, |v| {
                if room {
                    let _ = tx.push(v);
                }
            });
            if sound && room && valve.passing {
                gate.went.store(t, Ordering::Relaxed);
            }
            // The end was held back.
            when.store(stamp(&info, frames as usize, d.rate) - (valve.old.len() / n) as u64 * 1_000_000 / d.rate as u64, Ordering::Relaxed);
        }
    }
    Ok(client.stop_stream()?)
}

type Gates = Arc<Mutex<HashMap<u32, Arc<Gate>>>>;
/// Windows calls this when a program opens a session, a moment before it plays.
#[implement(IAudioSessionNotification)]
struct Watch {
    gates: Gates,
    wake: std::thread::Thread,
}
impl IAudioSessionNotification_Impl for Watch_Impl {
    fn OnSessionCreated(&self, new: Ref<IAudioSessionControl>) -> windows_core::Result<()> {
        if let Some(s) = new.as_ref().and_then(|c| session(c, "")) {
            let gates = lock(&self.gates).clone();
            let gate = gates.get(&s.pid).or_else(|| if gates.is_empty() { None } else { Family::now().above(s.pid).iter().find_map(|p| gates.get(p)) });
            if let Some(g) = gate.filter(|g| g.open.load(Ordering::SeqCst)) {
                if gates.contains_key(&s.pid) {
                    g.changed();
                    let _ = turn(&s.volume, true);
                    g.changed();
                } else {
                    // Just started by the program we pick up, and it may have to stay out. The loop decides.
                    g.after.fetch_max(now() + 300, Ordering::SeqCst);
                }
            }
        }
        self.wake.unpark();
        Ok(())
    }
}

/// All the programs being picked up. Dropping it gives them back.
pub struct Taps {
    device: Out,
    into: Sources,
    taps: BTreeMap<u32, Tap>,
    refused: HashMap<u32, (Instant, String)>,
    /// How many times we started again with a program that plays and was never heard.
    unheard: HashMap<u32, u32>,
    gates: Gates,
    /// Ancestors of each program, which never change.
    above: HashMap<u32, Vec<u32>>,
    /// Sessions we turned down.
    down: HashMap<String, (IAudioSessionControl, IChannelAudioVolume)>,
    managers: Vec<(String, IAudioSessionManager2)>,
    watch: IAudioSessionNotification,
}
impl Taps {
    /// `device` is where the programs play, `into` where their sound goes.
    pub fn new(device: &Out, into: Sources) -> Self {
        watch_over();
        let gates = Gates::default();
        let watch = Watch { gates: gates.clone(), wake: std::thread::current() }.into();
        Taps { device: device.clone(), into, taps: BTreeMap::new(), refused: HashMap::new(), unheard: HashMap::new(), gates, above: HashMap::new(), down: HashMap::new(), managers: Vec::new(), watch }
    }
    fn look(&mut self) -> Vec<Session> {
        let new = managers();
        if new.iter().map(|m| &m.0).ne(self.managers.iter().map(|m| &m.0)) {
            self.unwatch();
            for (_, m) in &new {
                // SAFETY: `watch` outlives its registration, see `unwatch`.
                let _ = unsafe { m.RegisterSessionNotification(&self.watch) };
            }
            self.managers = new;
        }
        sessions(&self.managers)
    }
    fn unwatch(&mut self) {
        for (_, m) in self.managers.drain(..) {
            let _ = unsafe { m.UnregisterSessionNotification(&self.watch) };
        }
    }
    /// A program that ended while it was down would find itself down the next time. Its session can
    /// still be changed as long as we hold it, and Windows remembers the last volume.
    fn ended(&mut self) {
        // SAFETY: as above.
        self.down.retain(|_, (c, v)| {
            let gone = !matches!(unsafe { c.GetState() }, Ok(s) if s != AudioSessionStateExpired);
            if gone {
                let _ = turn(v, false);
            }
            !gone
        });
    }
    /// Called often: follows the programs that come and go, and the person's choices.
    pub fn follow(&mut self, rules: &Rules) -> Option<Problem> {
        self.ended();
        let all = self.look();
        let me = std::process::id();
        let playing: Vec<u32> = all.iter().map(|s| s.pid).collect::<BTreeSet<_>>().into_iter().collect();
        self.above.retain(|p, _| playing.contains(p) || *p == me);
        if playing.iter().any(|p| !self.above.contains_key(p)) {
            let family = Family::now();
            for p in playing.iter().chain([&me]) {
                self.above.entry(*p).or_insert_with(|| family.above(*p));
            }
        }
        let above = &self.above;
        self.refused.retain(|p, (t, _)| playing.contains(p) && t.elapsed() < Duration::from_secs(5));
        let names: HashMap<u32, String> = playing.iter().filter_map(|p| Some((*p, program(*p)?))).collect();
        // Only programs that play where the system's sound goes: those sent elsewhere have a reason.
        let wanted = playing
            .iter()
            .copied()
            .filter(|p| *p != me && !above[p].contains(&me) && !self.refused.contains_key(p))
            .filter(|p| names.get(p).is_some_and(|n| rules.treats(&n.to_lowercase())) && all.iter().any(|s| s.pid == *p && s.device == self.device.id))
            .collect();
        let mut mine = above.get(&me).cloned().unwrap_or_default();
        mine.push(me);
        let plan = plan(&playing, &wanted, above, &mine);

        // Windows says a program is making sound and none of it comes in, or none goes on: we would keep
        // it quiet for nothing. We give it its volume back and start again: if still nothing comes in (some
        // protected sound never does) it stays as it was, and is heard.
        // The same if it was never heard at all, which also happens: it would go on untreated. A few times only,
        // because a program that records looks the same.
        let t = now();
        self.unheard.retain(|p, _| playing.contains(p));
        for (p, tap) in &mut self.taps {
            let g = &tap.gate;
            let on = g.came.load(Ordering::Relaxed).min(g.went.load(Ordering::Relaxed));
            let heard = g.heard.load(Ordering::SeqCst);
            if tap.owed.is_some_and(|o| on + 400 >= o) || heard && !tap.known {
                tap.owed = None;
            }
            tap.known = heard;
            if tap.owed.is_some_and(|o| t > o + 600) {
                eprintln!("nothing from {p} at {t}: came {} went {} after {} open {} heard {}", g.came.load(Ordering::Relaxed), g.went.load(Ordering::Relaxed), g.after.load(Ordering::SeqCst), g.open.load(Ordering::SeqCst), g.heard.load(Ordering::SeqCst));
                tap.stop.store(true, Ordering::Relaxed);
                tap.deaf = true;
                if !heard {
                    *self.unheard.entry(*p).or_default() += 1;
                }
            } else if tap.owed.is_none() && (heard || self.unheard.get(p).is_none_or(|n| *n < 5)) && all.iter().any(|s| s.device == self.device.id && tap.with.contains(&s.pid) && s.peak() > FAINT * 10.0 && (!heard || is_down(&s.volume))) {
                tap.owed = Some(t);
            }
        }
        // Those that end, or whose company has changed for the worse.
        let ends: Vec<u32> = self.taps.iter().filter(|(p, t)| !plan.contains_key(p) || t.deaf || t.thread.as_ref().is_none_or(|t| t.is_finished())).map(|(p, _)| *p).collect();
        for p in ends {
            let t = self.taps.remove(&p);
            if let Some(why) = t.as_ref().and_then(|t| lock(&t.failed).take()) {
                self.refused.insert(p, (Instant::now(), why.text));
            }
            self.give_back(&all, &t.map(|t| t.with.clone()).unwrap_or_default());
        }
        for (p, with) in &plan {
            if self.refused.contains_key(p) {
                continue;
            }
            let t = self.taps.entry(*p).or_insert_with(|| start(*p, &self.device, &self.into));
            let gone: Vec<u32> = t.with.iter().copied().filter(|q| !with.contains(q)).collect();
            t.with = with.clone();
            if t.gate.heard.load(Ordering::SeqCst) {
                for s in all.iter().filter(|s| with.contains(&s.pid)) {
                    if !matches!(turn(&s.volume, true), Ok(false)) {
                        t.gate.changed();
                    }
                    self.down.entry(s.name()).or_insert_with(|| (s.control.clone(), s.volume.clone()));
                }
                t.gate.open.store(true, Ordering::SeqCst);
            }
            for s in all.iter().filter(|s| gone.contains(&s.pid)) {
                let _ = turn(&s.volume, false);
            }
        }
        *lock(&self.gates) = self.taps.values().flat_map(|t| t.with.iter().map(|p| (*p, t.gate.clone()))).collect();
        self.refused.iter().next().map(|(p, (_, why))| Problem::Apps(format!("{}: {why}", names.get(p).map_or("?", |n| n))))
    }
    fn give_back(&self, all: &[Session], who: &[u32]) {
        let gone = {
            let mut l = lock(&self.into);
            let (stay, gone): (Vec<_>, Vec<_>) = l.from.drain(..).partition(|(p, _)| self.taps.contains_key(p));
            l.from = stay;
            gone
        };
        drop(gone); // not while the sound waits for the lock
        for s in all.iter().filter(|s| who.contains(&s.pid)) {
            let _ = turn(&s.volume, false);
        }
    }
}
fn start(pid: u32, d: &Out, into: &Sources) -> Tap {
    let (tx, rx) = rtrb::RingBuffer::new(d.channels * d.rate as usize);
    let follower = Follower::new(rx, d.channels, d.rate as f64, lock(into).rate, d.rate as usize / 50); // at most 20 ms in reserve
    let when = Arc::new(AtomicU64::new(0));
    lock(into).from.push((pid, Source { follower, rate: d.rate as f64, stamp: when.clone() }));
    let gate = Arc::new(Gate { open: AtomicBool::new(false), after: AtomicU64::new(0), ready: AtomicBool::new(false), heard: AtomicBool::new(false), came: AtomicU64::new(0), went: AtomicU64::new(0) });
    let (stop, failed) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None)));
    let (g, d, w) = (gate.clone(), d.clone(), std::thread::current());
    let thread = thread("sweet-spot-tap", &stop, &failed, move |s| pick_up(pid, &d, &g, tx, &when, &w, s));
    Tap { gate, stop, failed, thread, with: vec![pid], owed: None, deaf: false, known: false }
}
impl Drop for Taps {
    fn drop(&mut self) {
        lock(&self.gates).clear();
        self.unwatch();
        self.taps.clear();
        self.ended();
        restore();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn set(x: &[u32]) -> BTreeSet<u32> {
        x.iter().copied().collect()
    }
    #[test]
    fn families_are_picked_up_whole() {
        // 1 the desktop, 2 us, 3 a launcher, 4 its game, 5 a browser, 6 a part of it.
        let above: HashMap<u32, Vec<u32>> = [(1, vec![]), (3, vec![1]), (4, vec![3, 1]), (5, vec![1]), (6, vec![5, 1])].into();
        let mine = [1, 2];
        let p = plan(&[1, 3, 4, 5, 6], &set(&[1, 3, 4, 5, 6]), &above, &mine);
        assert_eq!(p, [(3, vec![3, 4]), (5, vec![5, 6])].into());
        // The game is left out: the launcher cannot be had without it. The browser does not care.
        let p = plan(&[1, 3, 4, 5, 6], &set(&[3, 5, 6]), &above, &mine);
        assert_eq!(p, [(5, vec![5, 6])].into());
        // The launcher is left out: the game comes alone.
        let p = plan(&[3, 4], &set(&[4]), &above, &mine);
        assert_eq!(p, [(4, vec![4])].into());
    }
    #[test]
    fn only_our_own_volumes_are_forgotten() {
        let blob = |x: [f32; 2]| [&[4, 0x20, 0, 0, 0, 0, 0, 0, 0x18][..], &[0; 15], &x[0].to_le_bytes(), &x[1].to_le_bytes()].concat();
        let mut b = blob([1e-4, 5e-5]);
        assert!(remembered(&mut b));
        assert_eq!(b, blob([1.0, 0.5]));
        for x in [[1.0, 1.0], [0.0, 0.0], [0.01, 0.0], [f32::NAN, 1e-4]] {
            assert!(!remembered(&mut blob(x)));
        }
    }
    #[test]
    fn full_volume_never_gets_turned_up() {
        let mut v = Valve { old: vec![], keep: 192, hot: None, passing: false };
        let mut t = 0;
        let mut run = |level: f32, trusted: bool| {
            t += 10;
            let mut top = 0.0f32;
            v.pass(&[level; 960], 2, trusted, t, |x| top = top.max(x.abs()));
            top
        };
        assert_eq!((run(0.5 * QUIET, false), run(0.5 * QUIET, false)), (0.0, 0.0));
        assert!(run(0.5 * QUIET, true) < 0.51); // opens gently
        assert!((run(0.5 * QUIET, true) - 0.5).abs() < 1e-4);
        assert_eq!(run(0.3, true), 0.0); // the packet before the loud one is held back too
        for _ in 0..4 {
            assert_eq!(run(0.2 * QUIET, true), 0.0);
        }
        run(0.2 * QUIET, true);
        assert!((run(0.2 * QUIET, true) - 0.2).abs() < 1e-4);
        assert_eq!(run(0.2 * QUIET, false), 0.0);
    }
}
