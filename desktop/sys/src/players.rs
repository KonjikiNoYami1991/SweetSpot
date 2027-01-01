//! Video players start the sound as much earlier as we delay it, if someone tells them the delay. On Linux
//! the system does, for all of them. Elsewhere some can be reached from outside and others by a small
//! script of ours; both are put in place only when the person asks.
use crate::*;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(windows)]
#[path = "mpc.rs"]
mod mpc;

/// Players look into this file twice a second.
const FILE: &str = "lag.txt";
const PIPE: &str = if cfg!(windows) { r"\\.\pipe\sweetspot-jellyfin" } else { "/tmp/sweetspot-jellyfin" };
const KEY: &str = "input-ipc-server=";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Player {
    pub id: &'static str,
    pub name: &'static str,
    /// Put in place by the person.
    pub on: bool,
    /// How much earlier the sound starts now, when the player lets us know.
    pub ms: Option<i64>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "what", content = "detail", rename_all = "lowercase")]
pub enum Refusal {
    /// The player is open and would write its settings over ours.
    Open,
    Failed(String),
}
impl<E: std::fmt::Display> From<E> for Refusal {
    fn from(e: E) -> Self {
        Refusal::Failed(e.to_string())
    }
}

/// Where players keep their things.
#[derive(Clone)]
pub struct Places {
    ours: PathBuf,
    jellyfin: Vec<PathBuf>,
    mpv: PathBuf,
    mpv_net: Option<PathBuf>,
    /// Settings file, folder for scripts.
    vlc: (PathBuf, PathBuf),
    smplayer: Option<PathBuf>,
}
impl Places {
    pub fn here() -> Option<Self> {
        let var = |k| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        Some(if cfg!(windows) {
            let (local, roaming) = (var("LOCALAPPDATA")?, var("APPDATA")?);
            Places {
                ours: local.join("Sweet Spot"),
                jellyfin: ["Jellyfin Desktop", "JellyfinDesktop", "JellyfinMediaPlayer", "Jellyfin Media Player"].map(|d| local.join(d)).into(),
                mpv: roaming.join("mpv"),
                mpv_net: Some(roaming.join("mpv.net")),
                vlc: (roaming.join("vlc/vlcrc"), roaming.join("vlc/lua/intf")),
                smplayer: var("USERPROFILE").map(|h| h.join(".smplayer")),
            }
        } else {
            let home = var("HOME")?;
            if cfg!(target_os = "macos") {
                let lib = home.join("Library");
                let data = lib.join("Application Support");
                Places {
                    ours: data.join("Sweet Spot"),
                    jellyfin: ["Jellyfin Desktop", "Jellyfin Media Player"].map(|d| data.join(d)).into(),
                    mpv: home.join(".config/mpv"),
                    mpv_net: None,
                    vlc: (lib.join("Preferences/org.videolan.vlc/vlcrc"), data.join("org.videolan.vlc/lua/intf")),
                    smplayer: None,
                }
            } else {
                let data = home.join(".local/share");
                Places { ours: data.join("Sweet Spot"), jellyfin: vec![data.join("jellyfin-desktop")], mpv: home.join(".config/mpv"), mpv_net: None, vlc: (home.join(".config/vlc/vlcrc"), data.join("vlc/lua/intf")), smplayer: None }
            }
        })
    }
    /// One settings file for each profile; older versions had a single one.
    fn jellyfin_files(&self) -> Vec<PathBuf> {
        let inside = |d: &Path| ["jellyfin-desktop.conf", "jellyfinmediaplayer.conf"].map(|f| d.join(f)).into_iter().filter(|f| f.is_file()).collect::<Vec<_>>();
        let mut all = Vec::new();
        for d in &self.jellyfin {
            all.extend(inside(d));
            for p in std::fs::read_dir(d.join("profiles")).into_iter().flatten().flatten() {
                all.extend(inside(&p.path()));
            }
        }
        all
    }
    fn script(&self, id: &str) -> Option<(PathBuf, &'static str)> {
        match id {
            "mpv" => Some((self.mpv.join("scripts/sweet-spot.lua"), include_str!("../../players/mpv.lua"))),
            "mpv.net" => Some((self.mpv_net.as_ref()?.join("scripts/sweet-spot.lua"), include_str!("../../players/mpv.lua"))),
            "vlc" => Some((self.vlc.1.join("sweetspot.lua"), include_str!("../../players/vlc.lua"))),
            _ => None,
        }
    }
    /// The players found on this computer. `seen`: programs that have played something.
    pub fn list(&self, seen: &[App]) -> Vec<Player> {
        let has = |id: &str| seen.iter().any(|a| a.id.eq_ignore_ascii_case(id));
        let script = |id| self.script(id).is_some_and(|(f, _)| f.is_file());
        let mut out = Vec::new();
        let conf = self.jellyfin_files();
        if !conf.is_empty() {
            out.push(Player { id: "jellyfin", name: "Jellyfin", on: conf.iter().all(|f| jellyfin_has(f)), ms: None });
        }
        if self.mpv.is_dir() || has("mpv") {
            out.push(Player { id: "mpv", name: "mpv", on: script("mpv"), ms: None });
        }
        if self.mpv_net.as_ref().is_some_and(|d| d.is_dir()) {
            out.push(Player { id: "mpv.net", name: "mpv.net", on: script("mpv.net"), ms: None });
        }
        if self.vlc.0.parent().is_some_and(Path::is_dir) {
            let on = script("vlc") && std::fs::read_to_string(&self.vlc.0).is_ok_and(|s| s.lines().any(|l| l.trim() == VLC_LUA));
            out.push(Player { id: "vlc", name: "VLC", on, ms: None });
        }
        if has("mpc-hc64") || has("mpc-hc") || has("mpc-be64") || has("mpc-be") || self.wanted("mpc") {
            out.push(Player { id: "mpc", name: "MPC-HC / MPC-BE", on: self.wanted("mpc"), ms: None });
        }
        if self.smplayer.as_ref().is_some_and(|d| d.is_dir()) || self.wanted("smplayer") || has("smplayer") || !smplayer_pipes().is_empty() {
            out.push(Player { id: "smplayer", name: "SMPlayer", on: self.wanted("smplayer"), ms: None });
        }
        out
    }
    /// Nothing to put in these players: this file only says that the person wants it.
    fn flag(&self, id: &str) -> PathBuf {
        self.ours.join(format!("{id}.on"))
    }
    fn wanted(&self, id: &str) -> bool {
        self.flag(id).is_file()
    }
    /// `open`: names of the programs that are running.
    pub fn connect(&self, id: &str, on: bool, open: &[String]) -> Result<(), Refusal> {
        let running = |f: fn(&str) -> bool| open.iter().any(|p| f(&p.to_lowercase()));
        match id {
            "jellyfin" => {
                // The server has the same name, but no interest in lips.
                if running(|p| p.contains("jellyfin") && (p.contains("desktop") || p.contains("player"))) {
                    return Err(Refusal::Open);
                }
                for f in self.jellyfin_files() {
                    jellyfin_set(&f, on)?;
                }
            }
            "vlc" => {
                if running(|p| p == "vlc") {
                    return Err(Refusal::Open);
                }
                self.put("vlc", on)?;
                let old = match std::fs::read_to_string(&self.vlc.0) {
                    Ok(s) => s,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
                    Err(e) => return Err(e.into()),
                };
                replace(&self.vlc.0, &vlcrc(&old, on).ok_or("lua-intf is already in use")?)?;
            }
            "mpc" | "smplayer" if on => replace(&self.flag(id), "")?,
            "mpc" | "smplayer" => std::fs::remove_file(self.flag(id))?,
            _ => self.put(id, on)?,
        }
        Ok(())
    }
    fn put(&self, id: &str, on: bool) -> Result<(), Refusal> {
        let (f, text) = self.script(id).ok_or("unknown player")?;
        if on {
            replace(&f, text)?;
        } else if let Err(e) = std::fs::remove_file(&f) {
            if e.kind() != std::io::ErrorKind::NotFound {
                return Err(e.into());
            }
        }
        Ok(())
    }
    /// A new version of the app may bring a new version of the scripts.
    fn refresh(&self) -> bool {
        let mut any = false;
        for id in ["mpv", "mpv.net", "vlc"] {
            let Some((f, text)) = self.script(id) else { continue };
            if let Ok(old) = std::fs::read_to_string(&f) {
                any = true;
                if old != text {
                    let _ = replace(&f, text);
                }
            }
        }
        any
    }
}
/// A new file put in place of the old one, so that a crash never leaves half of it.
fn replace(f: &Path, text: &str) -> std::io::Result<()> {
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d)?;
    }
    let new = f.with_extension("sweetspot-new");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, f)
}

// Jellyfin hands the lines of "Manual MPV Configuration" to its player as they are.
fn lines_of(v: &Value) -> Option<&str> {
    v.get("sections")?.get("other")?.get("other_conf")?.as_str()
}
fn jellyfin_has(f: &Path) -> bool {
    let v = std::fs::read(f).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
    v.as_ref().and_then(lines_of).is_some_and(|s| s.lines().any(|l| l.trim() == format!("{KEY}{PIPE}")))
}
fn jellyfin_set(f: &Path, on: bool) -> Result<(), Refusal> {
    let mut v: Value = serde_json::from_slice(&std::fs::read(f)?)?;
    let old = lines_of(&v).unwrap_or_default().to_string();
    let ours = format!("{KEY}{PIPE}");
    let mut lines: Vec<&str> = old.lines().filter(|l| l.trim() != ours).collect();
    if on {
        if lines.iter().any(|l| l.trim_start_matches([' ', '"']).starts_with(KEY)) {
            return Err(Refusal::Failed(format!("{KEY}… is already in use")));
        }
        lines.push(&ours);
    }
    let text = lines.join("\n");
    let sections = v.get_mut("sections").and_then(Value::as_object_mut).ok_or("unknown format")?;
    let other = sections.entry("other").or_insert(json!({})).as_object_mut().ok_or("unknown format")?;
    other.insert("other_conf".into(), json!(text));
    Ok(replace(f, &serde_json::to_string_pretty(&v)?)?)
}

const VLC_LUA: &str = "lua-intf=sweetspot";
/// VLC's settings: options by section, the untouched ones behind a `#`. `None`: the place is taken.
fn vlcrc(old: &str, on: bool) -> Option<String> {
    let mut lines: Vec<String> = old.lines().map(String::from).collect();
    let find = |lines: &[String], key: &str| lines.iter().position(|l| l.strip_prefix(key).is_some_and(|r| r.starts_with('=')));
    let mut set = |key: &str, section: &str, value: &dyn Fn(&str) -> Option<String>| {
        let at = find(&lines, key);
        let now = at.map_or("", |i| &lines[i][key.len() + 1..]).to_string();
        let new = value(&now)?;
        match at {
            Some(i) => lines[i] = if new.is_empty() { format!("#{key}=") } else { format!("{key}={new}") },
            None if new.is_empty() => {}
            None => {
                let line = format!("{key}={new}");
                if let Some(i) = find(&lines, &format!("#{key}")) {
                    lines[i] = line;
                } else if let Some(i) = lines.iter().position(|l| l.starts_with(&format!("[{section}]"))) {
                    lines.insert(i + 1, line);
                } else {
                    lines.extend([format!("[{section}]"), line]);
                }
            }
        }
        Some(())
    };
    set("lua-intf", "lua", &|v| match (on, v) {
        (true, "" | "dummy" | "sweetspot") => Some("sweetspot".into()),
        (true, _) => None,
        (false, "sweetspot") => Some(String::new()),
        (false, v) => Some(v.into()),
    })?;
    set("extraintf", "core", &|v| {
        let others = v.split(':').filter(|m| !m.is_empty() && *m != "luaintf");
        Some(others.chain(on.then_some("luaintf")).collect::<Vec<_>>().join(":"))
    })?;
    Some(lines.join("\n") + "\n")
}

/// What players hear about our delay. A player answers each change with a small jump, even a picture that
/// slows down for a moment: when a film starts nobody minds, later only a real change is worth it.
#[derive(Default)]
struct Told {
    said: i64,
    /// A slow average, and how many times we listened since the sound started.
    mean: f64,
    heard: u32,
}
impl Told {
    /// To be called twice a second.
    fn hear(&mut self, ms: Option<f64>) -> i64 {
        // Nothing plays: what was true before the pause will be true after it.
        let Some(ms) = ms else {
            self.heard = 0;
            return self.said;
        };
        // Another mode or another device.
        if (ms - self.mean).abs() > 20.0 {
            self.heard = 0;
        }
        self.heard += 1;
        let early = self.heard <= 12;
        self.mean += (ms - self.mean) / self.heard.min(if early { 4 } else { 20 }) as f64;
        let bear = if early { 3.0 } else { 10.0 };
        if (self.mean - self.said as f64).abs() >= bear {
            self.said = self.mean.round() as i64;
        }
        self.said
    }
}

trait Talk: Read + Write + Send {}
impl<T: Read + Write + Send> Talk for T {}
/// mpv inside another program, through its remote control.
struct Mpv {
    io: BufReader<Box<dyn Talk>>,
    app: String,
    /// The delay we gave it last, and the part of it that is ours, in seconds.
    gave: Option<f64>,
    ours: f64,
}
impl Mpv {
    fn reach(at: &str) -> std::io::Result<Self> {
        #[cfg(windows)]
        let io: Box<dyn Talk> = Box::new(std::fs::OpenOptions::new().read(true).write(true).open(at)?);
        #[cfg(unix)]
        let io: Box<dyn Talk> = {
            let s = std::os::unix::net::UnixStream::connect(at)?;
            s.set_read_timeout(Some(Duration::from_secs(1)))?;
            Box::new(s)
        };
        let mut m = Mpv { io: BufReader::new(io), app: String::new(), gave: None, ours: 0.0 };
        let pid = m.get("pid")?.and_then(|v| v.as_u64()).unwrap_or(0);
        m.app = backend::name_of(pid as u32).unwrap_or_default();
        // Another run of ours may have ended without putting things back: it left a note.
        m.ours = m.get("user-data/sweet-spot")?.and_then(|v| v.as_f64()).unwrap_or(0.0);
        if m.ours != 0.0 {
            m.gave = m.get("audio-delay")?.and_then(|v| v.as_f64());
        }
        Ok(m)
    }
    fn ask(&mut self, command: Value) -> std::io::Result<Value> {
        let line = json!({ "command": command, "request_id": 7 }).to_string() + "\n";
        self.io.get_mut().write_all(line.as_bytes())?;
        loop {
            let mut s = String::new();
            if self.io.read_line(&mut s)? == 0 {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            // Between the answers it also tells what happens in the film.
            match serde_json::from_str::<Value>(&s) {
                Ok(v) if v.get("request_id") == Some(&json!(7)) => return Ok(v),
                _ => {}
            }
        }
    }
    fn get(&mut self, name: &str) -> std::io::Result<Option<Value>> {
        let mut v = self.ask(json!(["get_property", name]))?;
        Ok((v["error"] == "success").then(|| v["data"].take()))
    }
    /// Keeps the sound `lag` seconds early while there is a film. Returns what is in force.
    fn step(&mut self, lag: f64) -> std::io::Result<f64> {
        let Some(now) = self.get("audio-delay")?.and_then(|v| v.as_f64()) else { return Ok(0.0) };
        // The program set its own delay again, as Jellyfin does when settings change: ours is no longer in it.
        if self.gave.is_some_and(|g| (g - now).abs() > 0.0005) {
            self.ours = 0.0;
        }
        let film = self.get("current-tracks/video")?.is_some_and(|v| v["image"] != true && v["albumart"] != true);
        let want = if film { lag } else { 0.0 };
        if (want - self.ours).abs() > 0.0005 {
            let to = now + self.ours - want;
            self.ask(json!(["set_property", "user-data/sweet-spot", want]))?;
            self.ask(json!(["set_property", "audio-delay", to]))?;
            (self.ours, self.gave) = (want, Some(to));
        }
        Ok(self.ours)
    }
}

/// SMPlayer starts an mpv of its own for each file, and talks to it through a pipe we can use too.
fn smplayer_pipes() -> Vec<String> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let all = std::fs::read_dir(r"\\.\pipe\").into_iter().flatten().flatten();
    all.filter_map(|p| p.file_name().into_string().ok()).filter(|n| n.contains("smplayer-mpv-")).map(|n| format!(r"\\.\pipe\{n}")).collect()
}

/// What the scripts read: when it was written, the delay, and who is treated.
fn note(ms: i64, who: &[(u32, String)]) -> String {
    let mut s = format!("{ms}\n");
    for (pid, name) in who {
        s += &format!("{pid}\t{name}\n");
    }
    s
}

pub(crate) fn run(shared: Arc<Shared>) {
    let Some(places) = Places::here() else { return };
    let file = places.ours.join(FILE);
    let (mut told, mut mpv, mut wrote) = (Told::default(), HashMap::<String, Mpv>::new(), (String::new(), None::<Instant>));
    let (mut looked, mut scripts, mut jellyfin, mut smplayer) = (None::<Instant>, false, false, false);
    #[cfg(windows)]
    let mut mpc = mpc::Mpc::default();
    loop {
        let quit = shared.quitting();
        let setup = shared.setup();
        let running = setup.on && !quit && lock(&shared.snap).running;
        let status = lock(&shared.sound).remote.as_ref().and_then(|r| r.status());
        let ms = if running { setup.lag(told.hear(status.and_then(|s| s.delay_ms))) } else { 0 };
        if looked.is_none_or(|t| t.elapsed() > Duration::from_secs(3)) {
            looked = Some(Instant::now());
            scripts = places.refresh();
            let conf = places.jellyfin_files();
            jellyfin = !conf.is_empty() && conf.iter().any(|f| jellyfin_has(f));
            smplayer = places.wanted("smplayer");
            let mut at = if smplayer { smplayer_pipes() } else { Vec::new() };
            at.extend(jellyfin.then(|| PIPE.to_string()));
            for p in at {
                if !mpv.contains_key(&p) {
                    if let Ok(m) = Mpv::reach(&p) {
                        mpv.insert(p, m);
                    }
                }
            }
        }
        let mut early = (None, None, None);
        mpv.retain(|at, m| {
            let (on, shown) = if at == PIPE { (jellyfin, &mut early.0) } else { (smplayer, &mut early.2) };
            let lag = if on && setup.rules.treats(&m.app) { ms as f64 / 1000.0 } else { 0.0 };
            // When it does not answer any more, it was closed.
            let Ok(s) = m.step(lag) else { return false };
            if s > 0.0 {
                *shown = Some((s * 1000.0).round() as i64);
            }
            true
        });
        #[cfg(windows)]
        {
            let now = mpc.step(if places.wanted("mpc") { ms } else { 0 }, &setup.rules);
            early.1 = now;
        }
        *lock(&shared.early) = early;
        if scripts {
            let who: Vec<_> = if ms > 0 { lock(&shared.treated).clone() } else { Vec::new() };
            let text = note(ms, &who);
            // Written again now and then, to say that we are still here.
            if text != wrote.0 || wrote.1.is_none_or(|t| t.elapsed() > Duration::from_secs(10)) {
                let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
                let _ = replace(&file, &format!("{at}\n{text}"));
                wrote = (text, Some(Instant::now()));
            }
        }
        if quit {
            let _ = std::fs::remove_file(&file);
            return;
        }
        for _ in 0..5 {
            if !shared.quitting() {
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn places(name: &str) -> Places {
        let d = std::env::temp_dir().join(format!("sweet-spot-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        Places { ours: d.join("ours"), jellyfin: vec![d.join("jf")], mpv: d.join("mpv"), mpv_net: None, vlc: (d.join("vlc/vlcrc"), d.join("vlc/lua/intf")), smplayer: None }
    }
    #[test]
    fn jellyfin_keeps_what_the_person_wrote() {
        let p = places("jf");
        let f = p.jellyfin[0].join("profiles/abc/jellyfin-desktop.conf");
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        let before = json!({ "sections": { "other": { "other_conf": "hwdec=no\n", "x": 1 }, "audio": { "channels": "7.1" } }, "version": 6 });
        std::fs::write(&f, before.to_string()).unwrap();
        assert_eq!(p.list(&[])[0], Player { id: "jellyfin", name: "Jellyfin", on: false, ms: None });
        assert_eq!(p.connect("jellyfin", true, &["Jellyfin Desktop".into()]), Err(Refusal::Open));
        p.connect("jellyfin", true, &["jellyfin".into()]).unwrap();
        p.connect("jellyfin", true, &[]).unwrap(); // twice is the same as once
        let read = || serde_json::from_slice::<Value>(&std::fs::read(&f).unwrap()).unwrap();
        assert_eq!(lines_of(&read()), Some(&*format!("hwdec=no\n{KEY}{PIPE}")));
        assert!(p.list(&[])[0].on && read()["sections"]["audio"]["channels"] == "7.1" && read()["version"] == 6);
        p.connect("jellyfin", false, &[]).unwrap();
        assert_eq!(lines_of(&read()), Some("hwdec=no"));
        std::fs::write(&f, json!({ "sections": { "other": { "other_conf": "input-ipc-server=mine" } } }).to_string()).unwrap();
        assert!(matches!(p.connect("jellyfin", true, &[]), Err(Refusal::Failed(_))));
    }
    #[test]
    fn vlc_keeps_its_other_settings() {
        let old = "[lua] # Lua interpreter\n\n#lua-intf=dummy\n\n[core] # core program\n\n#extraintf=\n\nextraintf=http\n";
        let on = vlcrc(old, true).unwrap();
        assert!(on.contains("\nlua-intf=sweetspot\n") && on.contains("\nextraintf=http:luaintf\n"), "{on}");
        assert_eq!(vlcrc(&on, true).unwrap(), on);
        let off = vlcrc(&on, false).unwrap();
        assert!(!off.contains("sweetspot") && !off.contains("luaintf") && off.contains("\nextraintf=http\n"), "{off}");
        assert_eq!(vlcrc("", true).unwrap(), "[lua]\nlua-intf=sweetspot\n[core]\nextraintf=luaintf\n");
        assert!(vlcrc("lua-intf=cli\n", true).is_none());
        let p = places("vlc");
        std::fs::create_dir_all(p.vlc.0.parent().unwrap()).unwrap();
        p.connect("vlc", true, &[]).unwrap();
        assert!(p.list(&[]).iter().any(|x| x.id == "vlc" && x.on));
        p.connect("vlc", false, &[]).unwrap();
        assert!(p.list(&[]).iter().any(|x| x.id == "vlc" && !x.on));
    }
    #[test]
    fn small_changes_are_not_worth_a_jump() {
        let mut t = Told::default();
        assert_eq!([Some(48.0), Some(50.0), None].map(|m| t.hear(m)), [48; 3]);
        // A figure that sways by ten is told once, and a new mode at once.
        let sway: Vec<_> = (0..200).map(|i| t.hear(Some(61.0 + 5.0 * (i as f64 / 9.0).sin()))).collect();
        assert!(sway[12..].iter().all(|m| *m == sway[12]) && (56..=66).contains(&sway[12]), "{sway:?}");
        assert_eq!([t.hear(Some(100.0)), t.hear(None)], [100; 2]);
    }
    /// Needs mpv: a real one is driven, as Jellyfin's would be.
    #[test]
    #[cfg(target_os = "linux")]
    fn mpv_starts_the_sound_earlier() {
        let d = std::env::temp_dir();
        let (sock, film) = (d.join(format!("sweet-spot-{}.sock", std::process::id())), "av://lavfi:testsrc=s=64x64:r=25");
        let Ok(mut c) = std::process::Command::new("mpv").args(["--no-config", "--vo=null", "--ao=null", "--really-quiet", "--idle", &format!("--input-ipc-server={}", sock.display()), film]).spawn() else { return };
        let mut m = (0..50).find_map(|_| { std::thread::sleep(Duration::from_millis(100)); Mpv::reach(sock.to_str()?).ok() }).unwrap();
        std::thread::sleep(Duration::from_millis(700));
        let delay = |m: &mut Mpv| (m.get("audio-delay").unwrap().unwrap().as_f64().unwrap() * 1000.0).round();
        assert_eq!((m.step(0.05).unwrap(), delay(&mut m)), (0.05, -50.0));
        m.ask(json!(["set_property", "audio-delay", 0.02])).unwrap(); // as when Jellyfin's settings change
        m.step(0.05).unwrap();
        assert_eq!(delay(&mut m), -30.0);
        drop(m); // killed, and started again
        let mut m = Mpv::reach(sock.to_str().unwrap()).unwrap();
        m.step(0.04).unwrap();
        assert_eq!(delay(&mut m), -20.0);
        m.step(0.0).unwrap();
        assert_eq!(delay(&mut m), 20.0);
        let _ = (c.kill(), c.wait(), std::fs::remove_file(sock));
    }
}
