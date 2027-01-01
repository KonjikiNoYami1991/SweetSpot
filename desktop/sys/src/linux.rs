//! PipeWire. A virtual 7.1 output becomes the system's default; what programs play there goes through
//! the engine and on to the real device. Programs left out are pointed at the real device.
use crate::*;
use pipewire as pw;
use pw::metadata::{Metadata, MetadataListener};
use pw::node::{Node, NodeListener};
use pw::properties::properties;
use pw::spa::param::audio::{AudioFormat, AudioInfoRaw};
use pw::spa::param::ParamType;
use pw::spa::pod::{serialize::PodSerializer, Object, Pod, Property, Value};
use pw::spa::utils::{Direction, SpaTypes};
use pw::stream::{StreamFlags, StreamListener, StreamRc};
use pw::types::ObjectType;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::atomic::AtomicI64;
use std::time::{Duration, Instant};
use sweetspot_core::layout::*;
use sweetspot_core::rack::standard;

const SINK: &str = "sweet-spot";
const PLAY: &str = "sweet-spot-output";
const RATE: u32 = 48000;
const IN: usize = 8;
const SETTLE: Duration = Duration::from_millis(500);
/// PipeWire's names for our positions, in the order of `SPEAKERS`.
const NAMES: [&str; NB] = ["FL", "FR", "FC", "LFE", "RL", "RR", "SL", "SR", "TFL", "TFR", "TRL", "TRR"];
const IDS: [u32; NB] = [
    pw::spa::sys::SPA_AUDIO_CHANNEL_FL,
    pw::spa::sys::SPA_AUDIO_CHANNEL_FR,
    pw::spa::sys::SPA_AUDIO_CHANNEL_FC,
    pw::spa::sys::SPA_AUDIO_CHANNEL_LFE,
    pw::spa::sys::SPA_AUDIO_CHANNEL_RL,
    pw::spa::sys::SPA_AUDIO_CHANNEL_RR,
    pw::spa::sys::SPA_AUDIO_CHANNEL_SL,
    pw::spa::sys::SPA_AUDIO_CHANNEL_SR,
    pw::spa::sys::SPA_AUDIO_CHANNEL_TFL,
    pw::spa::sys::SPA_AUDIO_CHANNEL_TFR,
    pw::spa::sys::SPA_AUDIO_CHANNEL_TRL,
    pw::spa::sys::SPA_AUDIO_CHANNEL_TRR,
];

#[derive(Clone, Default)]
struct Sink {
    name: String,
    label: String,
    serial: String,
    priority: i64,
}
struct PlayStream {
    node: Node,
    _listener: NodeListener,
    info: Rc<RefCell<(String, String, bool)>>, // id, name, playing
    /// What we last asked for: `Some(serial)` when sent to a device, `None` when left alone.
    sent: Option<String>,
    untouched: bool,
}
#[derive(Default)]
struct World {
    sinks: BTreeMap<u32, Sink>,
    /// node -> port -> channel name
    ports: BTreeMap<u32, BTreeMap<u32, String>>,
    port_owner: BTreeMap<u32, u32>,
    streams: BTreeMap<u32, PlayStream>,
    meta: Option<(Metadata, MetadataListener)>,
    meta_id: u32,
    configured: Option<String>,
    current: Option<String>,
}
/// The virtual output. It outlives changes of device, so programs never lose the place they play to.
struct Entry {
    swap: rtrb::Producer<rtrb::Producer<f32>>,
    _listener: StreamListener<(Option<rtrb::Producer<f32>>, rtrb::Consumer<rtrb::Producer<f32>>)>,
    stream: StreamRc,
    /// The delay programs have been told of, in milliseconds.
    told: i64,
    /// The same, with the person's own correction.
    said: i64,
}
struct Exit {
    since: Instant,
    target: String,
    pos: Vec<String>,
    /// What the device adds on its own, in nanoseconds: a Bluetooth speaker, for one.
    beyond: Arc<AtomicI64>,
    _listener: StreamListener<(Host, rtrb::Consumer<f32>, Vec<f32>)>,
    _stream: StreamRc,
}

fn node_name(json: Option<&str>) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(json?).ok()?.get("name")?.as_str().map(String::from)
}
fn bytes(o: Object) -> Vec<u8> {
    PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &Value::Object(o)).expect("a pod in memory").0.into_inner()
}
fn format(pos: &[u32]) -> Vec<u8> {
    let mut i = AudioInfoRaw::new();
    i.set_format(AudioFormat::F32LE);
    i.set_rate(RATE);
    i.set_channels(pos.len() as u32);
    let mut p = [0; pw::spa::param::audio::MAX_CHANNELS];
    p[..pos.len()].copy_from_slice(pos);
    i.set_position(p);
    bytes(Object { type_: SpaTypes::ObjectParamFormat.as_raw(), id: ParamType::EnumFormat.as_raw(), properties: i.into() })
}
/// Tells the programs that play to us how late their sound is heard. Players then start it that much
/// earlier, or show the picture that much later, without knowing anything about Sweet Spot.
fn tell(sink: &StreamRc, ns: i64) {
    let p = |key, value| Property::new(key, value);
    let b = bytes(Object {
        type_: SpaTypes::ObjectParamLatency.as_raw(),
        id: ParamType::Latency.as_raw(),
        properties: vec![
            p(pw::spa::sys::SPA_PARAM_LATENCY_direction, Value::Id(pw::spa::utils::Id(Direction::Input.as_raw()))),
            p(pw::spa::sys::SPA_PARAM_LATENCY_minNs, Value::Long(ns)),
            p(pw::spa::sys::SPA_PARAM_LATENCY_maxNs, Value::Long(ns)),
        ],
    });
    if let Some(p) = Pod::from_bytes(&b) {
        let _ = sink.update_params(&mut [p]);
    }
}
/// The longest delay named by a `Latency` object that describes what comes after us.
fn latency(pod: &Pod) -> Option<i64> {
    let (_, Value::Object(o)) = pw::spa::pod::deserialize::PodDeserializer::deserialize_any_from(pod.as_bytes()).ok()? else { return None };
    let get = |key| o.properties.iter().find(|p| p.key == key).map(|p| &p.value);
    if let Some(Value::Id(d)) = get(pw::spa::sys::SPA_PARAM_LATENCY_direction) {
        if d.0 != Direction::Input.as_raw() {
            return None;
        }
    }
    let rate = match get(pw::spa::sys::SPA_PARAM_LATENCY_maxRate) {
        Some(Value::Int(n)) => *n as i64 * 1_000_000_000 / RATE as i64,
        _ => 0,
    };
    let ns = match get(pw::spa::sys::SPA_PARAM_LATENCY_maxNs) {
        Some(Value::Long(n)) => *n,
        _ => 0,
    };
    Some((rate + ns).clamp(0, 2_000_000_000))
}
fn position(name: &str) -> Option<usize> {
    match name {
        "MONO" => Some(FC),
        n => NAMES.iter().position(|x| *x == n),
    }
}

fn enter(core: &pw::core::CoreRc) -> Result<Entry, pw::Error> {
    let (swap, next) = rtrb::RingBuffer::new(16);
    let sink = StreamRc::new(
        core.clone(),
        "Sweet Spot",
        properties! {
            "media.class" => "Audio/Sink", "node.name" => SINK, "node.description" => "Sweet Spot", "node.virtual" => "true",
            "node.group" => SINK, "node.link-group" => SINK, "node.latency" => "512/48000",
            // Never the system's first choice on its own: it becomes the default only while we ask for it.
            "priority.session" => "0", "priority.driver" => "0", "state.restore-props" => "false",
        },
    )?;
    let listener = sink
        .add_local_listener_with_user_data((None, next))
        .process(|s, (tx, next): &mut (Option<rtrb::Producer<f32>>, rtrb::Consumer<rtrb::Producer<f32>>)| {
            while let Ok(t) = next.pop() {
                *tx = Some(t);
            }
            let Some(mut b) = s.dequeue_buffer() else { return };
            let Some(d) = b.datas_mut().first_mut() else { return };
            let (at, len) = (d.chunk().offset() as usize, d.chunk().size() as usize);
            let Some(x) = d.data().and_then(|x| x.get(at..at + len)) else { return };
            let Some(tx) = tx else { return };
            // All or nothing, so channels never slip out of step.
            if tx.slots() * 4 >= x.len() {
                for v in x.chunks_exact(4) {
                    let _ = tx.push(f32::from_le_bytes([v[0], v[1], v[2], v[3]]));
                }
            }
        })
        .register()?;
    let f = format(&IDS[..IN]);
    sink.connect(Direction::Input, None, StreamFlags::MAP_BUFFERS | StreamFlags::RT_PROCESS, &mut [Pod::from_bytes(&f).expect("our own pod")])?;
    Ok(Entry { swap, _listener: listener, stream: sink, told: 0, said: 0 })
}
fn leave(core: &pw::core::CoreRc, shared: &Shared, entry: &mut Entry, target: &str, pos: &[String]) -> Result<Exit, pw::Error> {
    let host = shared.host(RATE as f64, standard(IN), pos.iter().map(|n| position(n)).collect());
    let n_out = pos.len();
    let (tx, rx) = rtrb::RingBuffer::new(IN * 32768);
    let _ = entry.swap.push(tx);
    let play = StreamRc::new(
        core.clone(),
        "Sweet Spot output",
        properties! {
            "media.class" => "Stream/Output/Audio", "media.type" => "Audio", "media.category" => "Playback", "node.name" => PLAY, "node.description" => "Sweet Spot",
            "application.name" => "Sweet Spot", "target.object" => target, "node.group" => SINK, "node.link-group" => SINK, "node.latency" => "512/48000",
            // Our channels are already the device's: nobody else should mix them again.
            "stream.dont-remix" => "true", "channelmix.upmix" => "false", "channelmix.normalize" => "false", "state.restore-target" => "false",
        },
    )?;
    let beyond = Arc::new(AtomicI64::new(0));
    let after = beyond.clone();
    let listener = play
        .add_local_listener_with_user_data((host, rx, vec![0.0f32; 16384 * n_out.max(IN)]))
        .param_changed(move |_, _, id, p| {
            if let (true, Some(ns)) = (id == ParamType::Latency.as_raw(), p.and_then(latency)) {
                after.store(ns, Ordering::Relaxed);
            }
        })
        .process(move |s, (host, rx, tmp)| {
            // The safe wrapper does not say how much sound this cycle needs.
            // SAFETY: the buffer is ours until it is queued again, at the end of this callback.
            let raw = unsafe { s.dequeue_raw_buffer() };
            if raw.is_null() {
                return;
            }
            let (asked, d) = unsafe {
                let b = &*(*raw).buffer;
                if b.n_datas == 0 {
                    s.queue_raw_buffer(raw);
                    return;
                }
                ((*raw).requested as usize, &mut *b.datas.cast::<pw::spa::buffer::Data>())
            };
            let stride = 4 * n_out;
            let mut done = 0;
            if let Some(out) = d.data() {
                let room = (out.len() / stride).min(16384);
                let want = if asked > 0 { asked.min(room) } else { room.min(1024) };
                let have = rx.slots() / IN;
                // The two streams run in one cycle, in no fixed order: one cycle of reserve is normal, more is delay.
                if have > want * 3 + 1024 {
                    if let Ok(c) = rx.read_chunk((have - want * 2) * IN) {
                        c.commit_all();
                    }
                }
                let take = (rx.slots() / IN).min(want);
                let x = &mut tmp[..want * IN];
                let gap = (want - take) * IN;
                x[..gap].fill(0.0);
                for v in &mut x[gap..] {
                    *v = rx.pop().unwrap_or(0.0);
                }
                host.outside(Some(have as f64 / RATE as f64 * 1000.0));
                host.push(x);
                let y = &mut tmp[..want * n_out];
                host.pull(y);
                for (o, v) in out.chunks_exact_mut(4).zip(y.iter()) {
                    o.copy_from_slice(&v.to_le_bytes());
                }
                done = want;
            }
            let c = d.chunk_mut();
            *c.offset_mut() = 0;
            *c.stride_mut() = stride as _;
            *c.size_mut() = (stride * done) as _;
            unsafe { s.queue_raw_buffer(raw) };
        })
        .register()?;
    let ids: Vec<u32> = pos
        .iter()
        .enumerate()
        .map(|(i, n)| match n.as_str() {
            "MONO" => pw::spa::sys::SPA_AUDIO_CHANNEL_MONO,
            n => position(n).map_or(pw::spa::sys::SPA_AUDIO_CHANNEL_START_Aux + i as u32, |c| IDS[c]),
        })
        .collect();
    let f = format(&ids);
    let flags = StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS | StreamFlags::RT_PROCESS;
    play.connect(Direction::Output, None, flags, &mut [Pod::from_bytes(&f).expect("our own pod")])?;
    Ok(Exit { since: Instant::now(), target: target.into(), pos: pos.to_vec(), beyond, _listener: listener, _stream: play })
}

/// PipeWire fills all of a 7.1 output from a stereo programme by itself. That is our job.
fn upmix(node: &Node, on: bool) {
    let b = bytes(Object {
        type_: SpaTypes::ObjectParamProps.as_raw(),
        id: ParamType::Props.as_raw(),
        properties: vec![Property::new(pw::spa::sys::SPA_PROP_params, Value::Struct(vec![Value::String("channelmix.upmix".into()), Value::Bool(on)]))],
    });
    if let Some(p) = Pod::from_bytes(&b) {
        node.set_param(ParamType::Props, 0, p);
    }
}

impl World {
    fn add(&mut self, me: &Rc<RefCell<World>>, reg: &pw::registry::RegistryRc, g: &pw::registry::GlobalObject<&pw::spa::utils::dict::DictRef>) {
        let Some(p) = g.props else { return };
        let get = |k: &str| p.get(k).unwrap_or_default().to_string();
        match g.type_ {
            ObjectType::Node => match p.get("media.class") {
                Some("Audio/Sink" | "Audio/Duplex") if p.get("node.name") != Some(SINK) => {
                    let label = [get("node.description"), get("node.nick"), get("node.name")].into_iter().find(|s| !s.is_empty()).unwrap_or_default();
                    self.sinks.insert(g.id, Sink { name: get("node.name"), label, serial: get("object.serial"), priority: get("priority.session").parse().unwrap_or(0) });
                }
                Some("Stream/Output/Audio") if p.get("node.name") != Some(PLAY) => {
                    let Ok(node) = reg.bind::<Node, _>(g) else { return };
                    let first = [get("application.name"), get("node.name")].into_iter().find(|s| !s.is_empty()).unwrap_or_default();
                    let info = Rc::new(RefCell::new((first.clone(), first, false)));
                    let i = info.clone();
                    let listener = node
                        .add_listener_local()
                        .info(move |n| {
                            let mut i = i.borrow_mut();
                            i.2 = matches!(n.state(), pw::node::NodeState::Running);
                            let Some(p) = n.props() else { return };
                            let some = |k: &str| p.get(k).filter(|s| !s.is_empty()).map(String::from);
                            if let Some(id) = some("application.process.binary").or_else(|| some("application.name")).or_else(|| some("node.name")) {
                                i.0 = id;
                            }
                            if let Some(n) = some("application.name").or_else(|| some("node.name")) {
                                i.1 = n;
                            }
                        })
                        .register();
                    self.streams.insert(g.id, PlayStream { node, _listener: listener, info, sent: None, untouched: true });
                }
                _ => {}
            },
            ObjectType::Port if p.get("port.direction") == Some("in") => {
                if let (Ok(node), Ok(n)) = (get("node.id").parse(), get("port.id").parse()) {
                    self.ports.entry(node).or_default().insert(n, get("audio.channel"));
                    self.port_owner.insert(g.id, node);
                }
            }
            ObjectType::Metadata if p.get("metadata.name") == Some("default") => {
                let Ok(m) = reg.bind::<Metadata, _>(g) else { return };
                let me = Rc::downgrade(me);
                let l = m
                    .add_listener_local()
                    .property(move |subject, key, _, value| {
                        let Some(me) = me.upgrade() else { return 0 };
                        let Ok(mut w) = me.try_borrow_mut() else { return 0 };
                        if subject == 0 {
                            match key {
                                Some("default.configured.audio.sink") => w.configured = node_name(value),
                                Some("default.audio.sink") => w.current = node_name(value),
                                None => (w.configured, w.current) = (None, None),
                                _ => {}
                            }
                        }
                        0
                    })
                    .register();
                self.meta = Some((m, l));
                self.meta_id = g.id;
            }
            _ => {}
        }
    }
    fn remove(&mut self, id: u32) {
        self.sinks.remove(&id);
        self.ports.remove(&id);
        self.streams.remove(&id);
        if let Some(n) = self.port_owner.remove(&id) {
            // Ports go away one by one when a device changes profile; ask for the rest again.
            self.ports.remove(&n);
        }
        if self.meta.is_some() && self.meta_id == id {
            self.meta = None;
        }
    }
    fn channels(&self, id: u32) -> Vec<String> {
        self.ports.get(&id).map(|p| p.values().cloned().collect()).unwrap_or_default()
    }
    fn set_default(&self, name: Option<&str>) {
        if let Some((m, _)) = &self.meta {
            let v = name.map(|n| serde_json::json!({ "name": n }).to_string());
            m.set_property(0, "default.configured.audio.sink", v.as_ref().map(|_| "Spa:String:JSON"), v.as_deref());
        }
    }
    fn send_to(&self, stream: u32, serial: Option<&str>) {
        if let Some((m, _)) = &self.meta {
            m.set_property(stream, "target.object", serial.map(|_| "Spa:Id"), serial);
        }
    }
}

#[derive(Default)]
struct Driver {
    exit: Option<Exit>,
    entry: Option<Entry>,
    /// The default to give back when we stop: `Some(None)` when the person never chose one.
    before: Option<Option<String>>,
    seen: BTreeMap<String, String>,
}
impl Driver {
    fn tick(&mut self, w: &mut World, core: &pw::core::CoreRc, shared: &Shared) {
        let setup = if shared.quitting() { Setup::default() } else { shared.setup() };
        let mut problem = None;
        let system = |w: &World| w.configured.clone().filter(|n| n != SINK).or(w.current.clone().filter(|n| n != SINK));
        if setup.on && w.meta.is_some() {
            // A default chosen while we run is a request to play there.
            match (&self.before, w.configured.as_deref()) {
                (None, now) => self.before = Some(now.filter(|n| *n != SINK).map(String::from)),
                (Some(_), Some(now)) if now != SINK => self.before = Some(Some(now.into())),
                _ => {}
            }
            let by_name = |n: &str| w.sinks.iter().find(|(_, s)| s.name == n).map(|(i, _)| *i);
            let id = setup
                .output
                .as_deref()
                .and_then(by_name)
                .or_else(|| self.before.as_ref().and_then(|b| b.as_deref()).and_then(by_name))
                .or_else(|| system(w).as_deref().and_then(by_name))
                .or_else(|| w.sinks.iter().max_by_key(|(_, s)| s.priority).map(|(i, _)| *i));
            match id.map(|i| (w.sinks[&i].clone(), w.channels(i))) {
                Some((s, pos)) if !pos.is_empty() && pos.len() <= 32 => {
                    if self.exit.as_ref().is_none_or(|c| c.target != s.name || c.pos != pos) {
                        self.exit = None;
                        if let Err(e) = self.open(core, shared, &s.name, &pos) {
                            problem = Some(Problem::Service(e.to_string()));
                        }
                    }
                    if self.exit.is_some() {
                        if w.configured.as_deref() != Some(SINK) {
                            w.set_default(Some(SINK));
                        }
                        // A player moved in the same instant as the output can stop delivering sound (seen
                        // with PipeWire 1.0.5), so programs move once the new output has settled.
                        let settled = self.exit.as_ref().is_some_and(|e| e.since.elapsed() > SETTLE);
                        self.sort(w, &setup.rules, &s.serial, settled);
                    }
                }
                Some(_) => {} // its ports are on their way
                None => {
                    problem = Some(Problem::Output);
                    self.stop(w, shared);
                }
            }
        } else {
            self.stop(w, shared);
        }
        self.tell(shared);
        self.report(w, shared, system(w), problem);
    }
    fn tell(&mut self, shared: &Shared) {
        let (Some(entry), Some(exit)) = (&mut self.entry, &self.exit) else { return };
        let Some(own) = lock(&shared.sound).remote.as_ref().and_then(|r| r.status()).and_then(|s| s.delay_ms) else { return };
        let ms = own + exit.beyond.load(Ordering::Relaxed) as f64 / 1e6;
        // A player answers each change with a small jump: only real ones are worth it.
        if (ms - entry.told as f64).abs() >= 6.0 {
            entry.told = (ms / 5.0).round() as i64 * 5;
        }
        let say = lock(&shared.setup).lag(entry.told);
        if say != entry.said {
            entry.said = say;
            tell(&entry.stream, say * 1_000_000);
        }
    }
    fn open(&mut self, core: &pw::core::CoreRc, shared: &Shared, target: &str, pos: &[String]) -> Result<(), pw::Error> {
        let mut entry = match self.entry.take() {
            Some(e) => e,
            None => enter(core)?,
        };
        self.exit = Some(leave(core, shared, &mut entry, target, pos)?);
        self.entry = Some(entry);
        Ok(())
    }
    fn sort(&mut self, w: &mut World, rules: &Rules, serial: &str, settled: bool) {
        let mut moves = Vec::new();
        for (id, s) in &mut w.streams {
            let want = (!rules.treats(&s.info.borrow().0)).then(|| serial.to_string());
            if s.untouched {
                upmix(&s.node, false);
                s.untouched = false;
            }
            if settled && s.sent != want {
                moves.push((*id, want.clone()));
                s.sent = want;
            }
        }
        for (id, to) in moves {
            w.send_to(id, to.as_deref());
        }
    }
    fn stop(&mut self, w: &mut World, shared: &Shared) {
        if let Some(b) = self.before.take() {
            w.set_default(b.as_deref());
            let moved: Vec<u32> = w.streams.iter().filter(|(_, s)| s.sent.is_some()).map(|(i, _)| *i).collect();
            for id in moved {
                w.send_to(id, None);
            }
            for s in w.streams.values_mut() {
                if !s.untouched {
                    upmix(&s.node, true);
                }
                (s.untouched, s.sent) = (true, None);
            }
        }
        self.entry = None;
        if self.exit.take().is_some() {
            shared.unplug();
        }
    }
    fn report(&mut self, w: &World, shared: &Shared, system: Option<String>, problem: Option<Problem>) {
        let mut apps: BTreeMap<String, App> = BTreeMap::new();
        for s in w.streams.values() {
            let (id, name, playing) = s.info.borrow().clone();
            self.seen.insert(id.clone(), name.clone());
            apps.entry(id.clone()).or_insert(App { id, name, playing: false }).playing |= playing;
        }
        for (id, name) in &self.seen {
            apps.entry(id.clone()).or_insert_with(|| App { id: id.clone(), name: name.clone(), playing: false });
        }
        let devices = w.sinks.iter().map(|(i, s)| Device { id: s.name.clone(), name: s.label.clone(), channels: w.channels(*i).len(), default: Some(&s.name) == system.as_ref(), cable: false }).collect();
        *lock(&shared.snap) = Snapshot { devices, apps: apps.into_values().collect(), running: self.exit.is_some(), output: self.exit.as_ref().map(|c| c.target.clone()), capture: None, problem };
    }
}

pub fn name_of(pid: u32) -> Option<String> {
    Some(std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()?.trim().into())
}
pub fn running() -> Vec<String> {
    Vec::new()
}

pub fn run(shared: Arc<Shared>) {
    pw::init();
    while !shared.quitting() {
        if let Err(e) = session(&shared) {
            *lock(&shared.snap) = Snapshot { problem: Some(Problem::Service(e.to_string())), ..Default::default() };
        }
        shared.unplug();
        // The service went away or never was there: keep trying, it may be restarting.
        for _ in 0..10 {
            if !shared.quitting() {
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

fn session(shared: &Arc<Shared>) -> Result<(), pw::Error> {
    let main = pw::main_loop::MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&main, None)?;
    let core = context.connect_rc(None)?;
    let reg = core.get_registry_rc()?;
    let world = Rc::new(RefCell::new(World::default()));
    let _core = core
        .add_listener_local()
        .error({
            let main = main.downgrade();
            move |id, _, res, _| {
                // EPIPE on the core itself: the service is gone.
                if let (0, -32, Some(m)) = (id, res, main.upgrade()) {
                    m.quit();
                }
            }
        })
        .register();
    let _reg = reg
        .add_listener_local()
        .global({
            let (w, r) = (world.clone(), reg.downgrade());
            move |g| {
                if let Some(r) = r.upgrade() {
                    w.borrow_mut().add(&w, &r, g);
                }
            }
        })
        .global_remove({
            let w = world.clone();
            move |id| w.borrow_mut().remove(id)
        })
        .register();
    let driver = RefCell::new(Driver::default());
    let timer = main.loop_().add_timer({
        let (w, core, shared, main) = (world.clone(), core.clone(), shared.clone(), main.downgrade());
        let left = std::cell::Cell::new(3);
        move |_| {
            driver.borrow_mut().tick(&mut w.borrow_mut(), &core, &shared);
            if shared.quitting() {
                // A few more turns, so that the last requests reach the service.
                left.set(left.get() - 1);
                if let (0, Some(m)) = (left.get(), main.upgrade()) {
                    m.quit();
                }
            }
        }
    });
    let _ = timer.update_timer(Some(Duration::from_millis(50)), Some(Duration::from_millis(50)));
    main.run();
    let mut w = world.borrow_mut();
    w.streams.clear();
    w.meta = None;
    Ok(())
}
