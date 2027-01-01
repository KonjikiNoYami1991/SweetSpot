//! Core Audio. A process tap picks up what programs send to a device and keeps it from being heard;
//! a private aggregate device brings the tap and the real output under one clock. No driver needed.
//! Needs macOS 14.2 and the permission to record system audio.
use crate::*;
use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_core_audio::*;
use objc2_core_audio_types::{AudioBufferList, AudioStreamBasicDescription, AudioTimeStamp};
use objc2_core_foundation::CFDictionary;
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString};
use std::collections::BTreeMap;
use std::ffi::{c_void, CStr};
use std::ptr::NonNull;
use std::time::{Duration, Instant};
use sweetspot_core::layout::*;
use sweetspot_core::rack::standard;

const ME: &str = "Sweet Spot";
const OUT: u32 = kAudioObjectPropertyScopeOutput;
const ANY: u32 = kAudioObjectPropertyScopeGlobal;
type Id = AudioObjectID;
const SYSTEM: Id = kAudioObjectSystemObject as Id;

fn address(sel: u32, scope: u32) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress { mSelector: sel, mScope: scope, mElement: 0 }
}
/// Raw bytes of a property, 8-byte aligned. `None` if the object does not have it.
fn read(id: Id, sel: u32, scope: u32) -> Option<(Vec<u64>, usize)> {
    let a = address(sel, scope);
    let mut size = 0u32;
    // SAFETY: the buffer is as large as the size we pass, and Core Audio writes at most that.
    unsafe {
        if AudioObjectGetPropertyDataSize(id, NonNull::from(&a), 0, std::ptr::null(), NonNull::from(&mut size)) != 0 || size == 0 {
            return None;
        }
        let mut b = vec![0u64; (size as usize).div_ceil(8)];
        let p = NonNull::new(b.as_mut_ptr().cast::<c_void>())?;
        (AudioObjectGetPropertyData(id, NonNull::from(&a), 0, std::ptr::null(), NonNull::from(&mut size), p) == 0).then_some((b, size as usize))
    }
}
/// For plain numbers only.
fn value<T: Copy + Default>(id: Id, sel: u32, scope: u32) -> Option<T> {
    let (b, n) = read(id, sel, scope)?;
    // SAFETY: `T` is a plain number and the buffer holds at least that many bytes.
    (n >= size_of::<T>()).then(|| unsafe { b.as_ptr().cast::<T>().read() })
}
fn words(id: Id, sel: u32, scope: u32) -> Vec<u32> {
    let Some((b, n)) = read(id, sel, scope) else { return Vec::new() };
    b.iter().flat_map(|v| [*v as u32, (*v >> 32) as u32]).take(n / 4).collect() // little-endian, as every Mac we support
}
fn string(id: Id, sel: u32) -> Option<String> {
    let p: usize = value(id, sel, ANY)?;
    // SAFETY: the property is a CFString handed over with a reference that is now ours; it is also an NSString.
    unsafe { Retained::from_raw(p as *mut NSString) }.map(|s| s.to_string())
}
fn channels(id: Id) -> usize {
    let w = words(id, kAudioDevicePropertyStreamConfiguration, OUT);
    // AudioBufferList: count, padding, then {channels, bytes, pointer} of 16 bytes each.
    (0..w.first().copied().unwrap_or(0) as usize).filter_map(|i| w.get(2 + i * 4)).sum::<u32>() as usize
}
/// Speaker of each channel, from the layout set in Audio MIDI Setup.
fn positions(id: Id, n: usize) -> Positions {
    let w = words(id, kAudioDevicePropertyPreferredChannelLayout, OUT);
    let count = w.get(2).copied().unwrap_or(0) as usize;
    let v: Positions = (0..count.min(n))
        .map(|i| match w.get(3 + i * 5).copied().unwrap_or(0) {
            1 => Some(FL),
            2 => Some(FR),
            3 | 42 => Some(FC),
            4 => Some(LFE),
            5 | 10 => Some(SL),
            6 | 11 => Some(SR),
            33 => Some(BL),
            34 => Some(BR),
            13 => Some(TFL),
            15 => Some(TFR),
            16 | 52 => Some(TBL),
            18 | 54 => Some(TBR),
            _ => None,
        })
        .collect();
    // Without a usable layout the usual order is the best guess.
    if v.len() == n && v.contains(&Some(FL)) && v.contains(&Some(FR)) { v } else { standard(n) }
}

#[derive(Clone)]
struct Out {
    id: Id,
    uid: String,
    name: String,
    channels: usize,
    cable: bool,
}
fn outputs() -> Vec<Out> {
    words(SYSTEM, kAudioHardwarePropertyDevices, ANY)
        .into_iter()
        .filter_map(|id| {
            let channels = channels(id);
            let name = string(id, kAudioObjectPropertyName)?;
            let kind: u32 = value(id, kAudioDevicePropertyTransportType, ANY).unwrap_or(0);
            // An aggregate cannot hold another aggregate, so those cannot be used.
            (channels > 0 && kind != kAudioDeviceTransportTypeAggregate && name != ME).then_some(())?;
            Some(Out { id, uid: string(id, kAudioDevicePropertyDeviceUID)?, name, channels, cable: kind == kAudioDeviceTransportTypeVirtual })
        })
        .collect()
}

struct Process {
    object: Id,
    pid: u32,
    app: String,
    playing: bool,
}
pub fn name_of(pid: u32) -> Option<String> {
    let mut buf = [0u8; 4096];
    // SAFETY: the size passed is that of the buffer.
    let n = unsafe { libc::proc_pidpath(pid as i32, buf.as_mut_ptr().cast(), buf.len() as u32) };
    app_of(&String::from_utf8_lossy(&buf[..n.max(0) as usize]))
}
pub fn running() -> Vec<String> {
    let mut pids = vec![0i32; 16384];
    // SAFETY: the size passed is that of the buffer, in bytes.
    let n = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), (pids.len() * 4) as i32) };
    pids.truncate(n.max(0) as usize);
    pids.into_iter().filter_map(|p| name_of(p as u32)).collect()
}
fn processes() -> Vec<Process> {
    let me = std::process::id() as i32;
    words(SYSTEM, kAudioHardwarePropertyProcessObjectList, ANY)
        .into_iter()
        .filter_map(|object| {
            let pid: i32 = value(object, kAudioProcessPropertyPID, ANY)?;
            (pid != me).then_some(())?;
            Some(Process { object, pid: pid as u32, app: name_of(pid as u32)?, playing: value::<u32>(object, kAudioProcessPropertyIsRunningOutput, ANY).unwrap_or(0) != 0 })
        })
        .collect()
}
/// Helpers live inside the bundle of the program they belong to: the outermost one is what people know.
fn app_of(path: &str) -> Option<String> {
    let bundle = path.split('/').find_map(|p| p.strip_suffix(".app"));
    let name = bundle.or_else(|| path.rsplit('/').next()).filter(|s| !s.is_empty())?;
    Some(if name.starts_with("com.apple.WebKit") { "Safari".into() } else { name.into() })
}
fn myself() -> Option<Id> {
    let (a, pid) = (address(kAudioHardwarePropertyTranslatePIDToProcessObject, ANY), std::process::id() as i32);
    let (mut id, mut size) = (0u32, 4u32);
    // SAFETY: a pid goes in, an object id comes out, both four bytes.
    let r = unsafe { AudioObjectGetPropertyData(SYSTEM, NonNull::from(&a), 4, (&raw const pid).cast(), NonNull::from(&mut size), NonNull::from(&mut id).cast()) };
    (r == 0 && id != 0).then_some(id)
}

/// Which processes the tap hears.
#[derive(Clone, PartialEq, Debug)]
enum Hears {
    AllBut(Vec<Id>),
    Only(Vec<Id>),
}
struct Io {
    host: Host,
    rate: f64,
    input: Vec<f32>,
    output: Vec<f32>,
}
struct Chain {
    output: String,
    capture: String,
    hears: Hears,
    rate: f64,
    shape: (Positions, Positions),
    tap: Id,
    device: Id,
    proc_: AudioDeviceIOProcID,
    io: *mut Io,
}
impl Drop for Chain {
    fn drop(&mut self) {
        // SAFETY: once the procedure is destroyed Core Audio no longer calls it, so its data can go.
        unsafe {
            if self.proc_.is_some() {
                AudioDeviceStop(self.device, self.proc_);
                AudioDeviceDestroyIOProcID(self.device, self.proc_);
            }
            if self.device != 0 {
                AudioHardwareDestroyAggregateDevice(self.device);
            }
            AudioHardwareDestroyProcessTap(self.tap);
            if !self.io.is_null() {
                drop(Box::from_raw(self.io));
            }
        }
    }
}

unsafe extern "C-unwind" fn cycle(_: Id, _: NonNull<AudioTimeStamp>, input: NonNull<AudioBufferList>, heard: NonNull<AudioTimeStamp>, output: NonNull<AudioBufferList>, played: NonNull<AudioTimeStamp>, data: *mut c_void) -> i32 {
    // SAFETY: `data` is the `Io` this procedure was made with, used by nobody else while it runs; the
    // lists are valid for the call and hold 32-bit floats, the only format of a device's I/O procedure.
    unsafe {
        let io = &mut *data.cast::<Io>();
        let (n_in, n_out) = io.host.channels();
        let list = |p: NonNull<AudioBufferList>| std::slice::from_raw_parts((&raw const (*p.as_ptr()).mBuffers).cast::<objc2_core_audio_types::AudioBuffer>(), (*p.as_ptr()).mNumberBuffers as usize);
        let outs = list(output);
        let Some(frames) = outs.iter().find(|b| b.mNumberChannels > 0).map(|b| b.mDataByteSize as usize / 4 / b.mNumberChannels as usize) else { return 0 };
        if frames * n_in > io.input.len() || frames * n_out > io.output.len() {
            return 0;
        }
        // The device's own microphones come first, the tap last.
        let x = &mut io.input[..frames * n_in];
        x.fill(0.0);
        if let Some(b) = list(input).last().filter(|b| b.mNumberChannels as usize == n_in && !b.mData.is_null()) {
            let from = std::slice::from_raw_parts(b.mData.cast::<f32>(), (b.mDataByteSize as usize / 4).min(x.len()));
            x[..from.len()].copy_from_slice(from);
        }
        // Both on the device's own clock, in frames.
        let way = played.as_ref().mSampleTime - heard.as_ref().mSampleTime;
        io.host.outside((0.0..48000.0).contains(&way).then_some(way / io.rate * 1000.0));
        io.host.push(x);
        let y = &mut io.output[..frames * n_out];
        io.host.pull(y);
        let mut first = 0;
        for b in outs {
            let n = b.mNumberChannels as usize;
            if b.mData.is_null() || n == 0 {
                continue;
            }
            let to = std::slice::from_raw_parts_mut(b.mData.cast::<f32>(), b.mDataByteSize as usize / 4);
            for (t, f) in to.chunks_exact_mut(n).zip(y.chunks_exact(n_out)) {
                for (c, t) in t.iter_mut().enumerate() {
                    *t = f.get(first + c).copied().unwrap_or(0.0);
                }
            }
            first += n;
        }
    }
    0
}

fn numbers(v: &[Id]) -> Retained<NSArray<NSNumber>> {
    NSArray::from_retained_slice(&v.iter().map(|i| NSNumber::new_u32(*i)).collect::<Vec<_>>())
}
fn key(k: &CStr) -> Retained<NSString> {
    NSString::from_str(&k.to_string_lossy())
}
fn dict(items: &[(&CStr, Retained<AnyObject>)]) -> Retained<NSDictionary<NSString, AnyObject>> {
    let keys: Vec<_> = items.iter().map(|(k, _)| key(k)).collect();
    let keys: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
    let values: Vec<_> = items.iter().map(|(_, v)| v.clone()).collect();
    NSDictionary::from_retained_objects(&keys, &values)
}
fn open(shared: &Shared, out: &Out, cap: &Out, hears: Hears, rate: f64) -> Result<Chain, Problem> {
    let fail = |what: &str, code: i32| Problem::Service(format!("{what}: {code}"));
    let uid = NSString::from_str(&cap.uid);
    // SAFETY: plain Objective-C calls with arguments of the declared types.
    let (desc, tap_uid) = unsafe {
        let a = CATapDescription::alloc();
        let d = match &hears {
            Hears::AllBut(v) => CATapDescription::initExcludingProcesses_andDeviceUID_withStream(a, &numbers(v), &uid, 0),
            Hears::Only(v) => CATapDescription::initWithProcesses_andDeviceUID_withStream(a, &numbers(v), &uid, 0),
        };
        d.setName(&NSString::from_str(ME));
        d.setPrivate(true);
        d.setMuteBehavior(CATapMuteBehavior::MutedWhenTapped);
        let u = d.UUID().UUIDString();
        (d, u)
    };
    let mut tap = 0;
    let r = unsafe { AudioHardwareCreateProcessTap(Some(&desc), &mut tap) };
    if r != 0 || tap == 0 {
        return Err(fail("process tap", r));
    }
    let mut c = Chain { output: out.uid.clone(), capture: cap.uid.clone(), hears, rate, shape: Default::default(), tap, device: 0, proc_: None, io: std::ptr::null_mut() };
    let format: AudioStreamBasicDescription = {
        let (b, n) = read(tap, kAudioTapPropertyFormat, ANY).ok_or_else(|| fail("tap format", 0))?;
        if n < size_of::<AudioStreamBasicDescription>() {
            return Err(fail("tap format", n as i32));
        }
        // SAFETY: a plain C structure of numbers, and the buffer is large enough.
        unsafe { b.as_ptr().cast::<AudioStreamBasicDescription>().read() }
    };
    let text = |s: &str| -> Retained<AnyObject> { Retained::into_super(Retained::into_super(NSString::from_str(s))) };
    let yes = |b: bool| -> Retained<AnyObject> { Retained::into_super(Retained::into_super(Retained::into_super(NSNumber::new_bool(b)))) };
    let list = |d: Retained<NSDictionary<NSString, AnyObject>>| -> Retained<AnyObject> {
        let a = NSArray::from_retained_slice(&[d]);
        // SAFETY: every Objective-C object is an AnyObject.
        unsafe { Retained::cast_unchecked(a) }
    };
    let d = dict(&[
        (kAudioAggregateDeviceNameKey, text(ME)),
        (kAudioAggregateDeviceUIDKey, text(&format!("sweet-spot-{tap_uid}"))),
        (kAudioAggregateDeviceMainSubDeviceKey, text(&out.uid)),
        (kAudioAggregateDeviceIsPrivateKey, yes(true)),
        (kAudioAggregateDeviceIsStackedKey, yes(false)),
        // Runs even when no program plays: the test tones need it.
        (kAudioAggregateDeviceTapAutoStartKey, yes(false)),
        (kAudioAggregateDeviceSubDeviceListKey, list(dict(&[(kAudioSubDeviceUIDKey, text(&out.uid))]))),
        (kAudioAggregateDeviceTapListKey, list(dict(&[(kAudioSubTapUIDKey, text(&tap_uid.to_string())), (kAudioSubTapDriftCompensationKey, yes(true))]))),
    ]);
    // SAFETY: NSDictionary and CFDictionary are the same object.
    let r = unsafe { AudioHardwareCreateAggregateDevice(&*Retained::as_ptr(&d).cast::<CFDictionary>(), NonNull::from(&mut c.device)) };
    if r != 0 || c.device == 0 {
        return Err(fail("aggregate device", r));
    }
    let n_in = (format.mChannelsPerFrame as usize).clamp(1, 32);
    let n_out = out.channels.min(32);
    c.shape = (positions(cap.id, n_in), positions(out.id, n_out));
    let host = shared.host(rate, c.shape.0.clone(), c.shape.1.clone());
    c.io = Box::into_raw(Box::new(Io { host, rate, input: vec![0.0; 16384 * n_in], output: vec![0.0; 16384 * n_out] }));
    let r = unsafe { AudioDeviceCreateIOProcID(c.device, Some(cycle), c.io.cast(), NonNull::from(&mut c.proc_)) };
    if r != 0 {
        return Err(fail("I/O procedure", r));
    }
    let r = unsafe { AudioDeviceStart(c.device, c.proc_) };
    if r != 0 {
        return Err(fail("start", r));
    }
    Ok(c)
}

pub fn run(shared: Arc<Shared>) {
    let mut chain: Option<Chain> = None;
    let mut seen: BTreeMap<String, ()> = BTreeMap::new();
    let mut deaf: Option<Instant> = None;
    let mut wait = Instant::now();
    let (mut failure, mut allowed) = (None, false);
    while !shared.quitting() {
        autoreleasepool(|_| {
            let (setup, outs, procs) = (shared.setup(), outputs(), processes());
            let default: u32 = value(SYSTEM, kAudioHardwarePropertyDefaultOutputDevice, ANY).unwrap_or(0);
            let of = |uid: &Option<String>| uid.as_ref().and_then(|u| outs.iter().find(|d| d.uid == *u));
            let system = outs.iter().find(|d| d.id == default);
            // Without a cable the programs play to the very device we use. With one (BlackHole and the
            // like, as the system's output) they can send more channels than the speakers have.
            let cap = of(&setup.capture).or_else(|| system.filter(|d| d.cable && setup.output.is_some())).or(system);
            let out = of(&setup.output).filter(|d| !d.cable || cap.is_some_and(|c| c.uid == d.uid)).or_else(|| cap.filter(|c| !c.cable)).or_else(|| outs.iter().find(|d| !d.cable));
            // Tapping one device and playing on another only makes sense through a cable.
            let cap = if cap.is_some_and(|c| c.cable) { cap } else { out };
            let mut problem = None;
            let pick = |on: bool| procs.iter().filter(|p| setup.rules.treats(&p.app) == on).map(|p| p.object).collect::<Vec<_>>();
            let hears = match (setup.rules.others, myself()) {
                (true, me) => Hears::AllBut(me.into_iter().chain(pick(false)).collect()),
                (false, _) => Hears::Only(pick(true)),
            };
            match (setup.on, out, cap) {
                (true, Some(out), Some(cap)) if hears != Hears::Only(Vec::new()) => {
                    let rate: f64 = value(out.id, kAudioDevicePropertyNominalSampleRate, ANY).unwrap_or(48000.0);
                    let same = chain.as_ref().is_some_and(|c| {
                        c.output == out.uid && c.capture == cap.uid && c.hears == hears && c.rate == rate && c.shape.1 == positions(out.id, out.channels.min(32)) && c.shape.0 == positions(cap.id, c.shape.0.len())
                    });
                    if !same && Instant::now() >= wait {
                        chain = None;
                        failure = None;
                        if !allowed {
                            // The very first time macOS asks the person, and may hold us here until they answer.
                            lock(&shared.snap).problem = Some(Problem::Permission);
                        }
                        match open(&shared, out, cap, hears, rate) {
                            Ok(c) => (chain, allowed) = (Some(c), true),
                            Err(e) => {
                                shared.unplug();
                                failure = Some(e);
                                wait = Instant::now() + Duration::from_secs(2);
                            }
                        }
                    }
                    problem = failure.clone();
                }
                (true, None, _) => {
                    chain = None;
                    shared.unplug();
                    problem = Some(Problem::Output);
                }
                _ => {
                    if chain.take().is_some() {
                        shared.unplug();
                    }
                    failure = None;
                }
            }
            // Without the permission the tap works but delivers nothing at all.
            let heard = lock(&shared.sound).remote.as_ref().and_then(|r| r.status()).is_none_or(|s| s.silent < 0.5);
            let playing = procs.iter().any(|p| p.playing && setup.rules.treats(&p.app));
            if chain.is_some() && playing && !heard {
                if deaf.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(6) && problem.is_none() {
                    problem = Some(Problem::Permission);
                }
            } else {
                deaf = None;
            }
            for p in &procs {
                if p.playing {
                    seen.insert(p.app.clone(), ());
                }
            }
            let apps = seen.keys().map(|a| App { id: a.clone(), name: a.clone(), playing: procs.iter().any(|p| p.app == *a && p.playing) }).collect();
            *lock(&shared.treated) = procs.iter().filter(|p| chain.is_some() && setup.rules.treats(&p.app)).map(|p| (p.pid, p.app.clone())).collect();
            let devices = outs.iter().map(|d| Device { id: d.uid.clone(), name: d.name.clone(), channels: d.channels, default: d.id == default, cable: d.cable }).collect();
            *lock(&shared.snap) = Snapshot { devices, apps, running: chain.is_some(), output: chain.as_ref().map(|c| c.output.clone()), capture: chain.as_ref().map(|c| c.capture.clone()), problem };
        });
        std::thread::sleep(Duration::from_millis(150));
    }
    drop(chain);
    shared.unplug();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helpers_belong_to_their_program() {
        assert_eq!(app_of("/Applications/Firefox.app/Contents/MacOS/plugin-container.app/Contents/MacOS/plugin-container").as_deref(), Some("Firefox"));
        assert_eq!(app_of("/usr/bin/afplay").as_deref(), Some("afplay"));
        assert_eq!(app_of("/System/Library/Frameworks/WebKit.framework/Versions/A/XPCServices/com.apple.WebKit.GPU.xpc/Contents/MacOS/com.apple.WebKit.GPU").as_deref(), Some("Safari"));
        assert_eq!(app_of(""), None);
    }
}
