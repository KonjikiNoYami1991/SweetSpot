//! Puts the engine between the computer's programs and the speakers.
//! Each system has its own way; all of them share the types in this file.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use sweetspot_core::params::Params;
use sweetspot_core::rack::{Host, Positions, Remote, Status, Tone};

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod backend;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod backend;
#[cfg(windows)]
#[path = "windows.rs"]
mod backend;

/// Call it first thing in `main`, and leave if it says so: on Windows the program starts a second copy
/// of itself, whose only work is to give the other programs their volume back if the first one is killed.
pub fn guard() -> bool {
    #[cfg(windows)]
    return backend::guard();
    #[cfg(not(windows))]
    false
}

/// Which programs go through Sweet Spot. Programs are named by `App::id`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Rules {
    /// Programs without a rule of their own.
    pub others: bool,
    pub apps: HashMap<String, bool>,
}
impl Default for Rules {
    fn default() -> Self {
        Rules { others: true, apps: HashMap::new() }
    }
}
impl Rules {
    pub fn treats(&self, id: &str) -> bool {
        self.apps.get(id).copied().unwrap_or(self.others)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub on: bool,
    /// Where the sound goes. `None`: the system's own choice.
    pub output: Option<String>,
    /// Windows and macOS: the output whose sound is picked up.
    pub capture: Option<String>,
    pub rules: Rules,
    /// Windows: no program may keep our devices for itself. Players then have to decode the sound
    /// they would have sent untouched, and we can process it.
    pub share: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub channels: usize,
    pub default: bool,
    /// A cable made of software, good as `Setup::capture`.
    pub cable: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct App {
    pub id: String,
    pub name: String,
    pub playing: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "what", content = "detail", rename_all = "lowercase")]
pub enum Problem {
    /// The system's audio service cannot be reached.
    Service(String),
    /// macOS: the permission to record system audio is missing.
    Permission,
    /// No device to play on.
    Output,
    /// Windows: a program keeps the output for itself. Its name, or nothing if we cannot tell.
    Busy(String),
    /// Per-program choices could not be applied.
    Apps(String),
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Snapshot {
    pub devices: Vec<Device>,
    pub apps: Vec<App>,
    pub running: bool,
    /// Device in use.
    pub output: Option<String>,
    pub capture: Option<String>,
    pub problem: Option<Problem>,
}

struct Sound {
    params: Params,
    bypass: bool,
    tone: Option<Tone>,
    remote: Option<Remote>,
}

pub(crate) struct Shared {
    setup: Mutex<Setup>,
    snap: Mutex<Snapshot>,
    sound: Mutex<Sound>,
    quit: AtomicBool,
}
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
#[allow(dead_code)]
impl Shared {
    fn setup(&self) -> Setup {
        lock(&self.setup).clone()
    }
    fn quitting(&self) -> bool {
        self.quit.load(Ordering::Relaxed)
    }
    /// A new chain for a pair of devices, with the settings in force.
    fn host(&self, rate: f64, in_pos: Positions, out_pos: Positions) -> Host {
        let mut s = lock(&self.sound);
        let (mut remote, host) = sweetspot_core::rack::host(rate, s.params, s.bypass, in_pos, out_pos);
        remote.tone(s.tone);
        s.remote = Some(remote);
        host
    }
    fn unplug(&self) {
        lock(&self.sound).remote = None;
    }
}

pub struct System {
    shared: Arc<Shared>,
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
}
impl Default for System {
    fn default() -> Self {
        Self::new()
    }
}
impl System {
    pub fn new() -> Self {
        let shared = Arc::new(Shared {
            setup: Default::default(),
            snap: Default::default(),
            sound: Mutex::new(Sound { params: Params::default(), bypass: false, tone: None, remote: None }),
            quit: AtomicBool::new(false),
        });
        let s = shared.clone();
        let thread = std::thread::Builder::new().name("sweet-spot".into()).spawn(move || backend::run(s)).ok();
        System { shared, thread: Mutex::new(thread) }
    }
    pub fn apply(&self, s: Setup) {
        *lock(&self.shared.setup) = s;
    }
    pub fn snapshot(&self) -> Snapshot {
        lock(&self.shared.snap).clone()
    }
    pub fn set(&self, p: Params) {
        let mut s = lock(&self.shared.sound);
        s.params = p;
        if let Some(r) = &mut s.remote {
            r.set(p);
        }
    }
    pub fn compare(&self, bypass: bool) {
        let mut s = lock(&self.shared.sound);
        s.bypass = bypass;
        if let Some(r) = &mut s.remote {
            r.compare(bypass);
        }
    }
    pub fn bypassed(&self) -> bool {
        lock(&self.shared.sound).bypass
    }
    pub fn tone(&self, t: Option<Tone>) {
        let mut s = lock(&self.shared.sound);
        s.tone = t;
        if let Some(r) = &mut s.remote {
            r.tone(t);
        }
    }
    pub fn status(&self) -> Option<Status> {
        lock(&self.shared.sound).remote.as_ref().and_then(|r| r.status())
    }
    /// Gives the sound back to the system and waits until it is done.
    pub fn shut(&self) {
        self.shared.quit.store(true, Ordering::Relaxed);
        if let Some(t) = lock(&self.thread).take() {
            // A system call can be stuck, for one waiting for the person to grant a permission.
            let until = Instant::now() + Duration::from_secs(3);
            while !t.is_finished() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(10));
            }
            if t.is_finished() {
                let _ = t.join();
            }
        }
    }
}
impl Drop for System {
    fn drop(&mut self) {
        self.shut();
    }
}
