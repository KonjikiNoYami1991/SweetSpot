//! The whole chain for one output device, and the plumbing around the audio callback.
use crate::binaural::{Binaural, Noise};
use crate::dsp::{Kind, Meter, MixEngine, OutStage, BLOCK};
use crate::layout::*;
use crate::params::{Params, Route};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    /// One channel of a 5.1 programme, through all the settings.
    Source(usize),
    /// Straight to one real speaker, through its calibration.
    Speaker(usize),
}

/// A device's channels as speaker positions, in stream order. `None`: a channel we have no name for.
pub type Positions = Vec<Option<usize>>;

pub fn standard(n: usize) -> Positions {
    layout_for(n).iter().map(|c| Some(*c)).chain(std::iter::repeat(None)).take(n).collect()
}

/// What the interface shows.
#[derive(Clone, Copy, Debug)]
pub struct Status {
    pub src_n: usize,
    pub kind: Kind,
    pub route: Route,
    pub level: Option<f64>,
    pub input: ([f32; NB], [f32; NB]),
    pub output: ([f32; NB], [f32; NB]),
    /// From a program's sound to what we make of it, measured while it plays.
    pub delay_ms: Option<f64>,
    /// Seconds since something other than silence came in.
    pub silent: f64,
    pub underruns: u32,
    /// Times a program's sound came late, times the device waited for us, frames queued for the device.
    pub trouble: (u32, u32, u32),
}

/// Which channels carry a programme. Players and systems often hand over a 5.1 or 7.1 stream whatever
/// they play, so the real layout has to be read from the sound. New channels count at once. Channels that
/// fall silent need patience, since a film can rest its surrounds: little when a pause announced a new
/// programme or when only the front pair is left, more when the answer is less clear.
/// The same as `Detector` in `lib/worklet.js`; `tests/parity.rs` compares the two.
pub struct Detector {
    age: [f64; NB],
    pub n: usize,
    pub sides: bool,
    quiet: f64,
    heard: f64,
    patience: f64,
    since: f64,
}
impl Default for Detector {
    fn default() -> Self {
        Detector { age: [f64::INFINITY; NB], n: 2, sides: true, quiet: 0.0, heard: 0.0, patience: 1.0, since: f64::INFINITY }
    }
}
impl Detector {
    /// Layout of the channels heard in the last `h` seconds. `exact`: also 3.0 and 4.0.
    fn layout(&self, h: f64, exact: bool) -> usize {
        let on = |c: usize| self.age[c] < h;
        let (sides, backs, mid, low) = (on(SL) || on(SR), on(BL) || on(BR), on(FC), on(LFE));
        if (TFL..=TBR).any(on) {
            return if sides && backs { 12 } else { 10 };
        }
        if sides && backs {
            return 8;
        }
        if !sides && !backs && !mid && !low {
            return 2;
        }
        match exact && !low && mid != (sides || backs) {
            true if mid => 3,
            true => 4,
            false => 6,
        }
    }
    fn covers(&self, c: usize) -> bool {
        let n = self.n;
        match c {
            FL | FR => true,
            FC => n != 2 && n != 4,
            LFE => n >= 6,
            TFL..=TBR => n >= 10,
            _ => n == 8 || n == 12 || (n > 3 && (c >= SL) == self.sides),
        }
    }
    /// `live[c]`: channel c is not silent. `most`: channels of the stream. Returns whether anything plays.
    pub fn step(&mut self, live: &[bool; NB], most: usize, dt: f64) -> bool {
        if !live.contains(&true) {
            self.quiet += dt;
            if self.quiet >= 0.25 {
                self.age.fill(f64::INFINITY);
                (self.heard, self.patience, self.since) = (0.0, 1.0, f64::INFINITY);
            }
            return false;
        }
        self.quiet = 0.0;
        self.heard += dt;
        self.since += dt;
        let mut more = false;
        for (c, &l) in live.iter().enumerate() {
            self.age[c] = if l { 0.0 } else { self.age[c] + dt };
            more |= l && !self.covers(c);
        }
        if most <= 2 {
            self.n = most;
            return true;
        }
        if more {
            if self.n <= 2 && self.since < 5.0 {
                self.patience = (self.patience * 2.0).min(8.0); // we were too quick
            }
            self.n = self.layout(3.0, false);
        } else if self.n != 2 && self.heard >= 0.3 && self.layout(self.patience, false) == 2 {
            self.n = 2;
            self.since = if self.heard < 1.0 { f64::INFINITY } else { 0.0 };
        } else if self.n >= 8 && self.heard >= 1.0 {
            self.n = self.layout(3.0, false);
        } else if self.n == 6 && self.heard >= 4.0 {
            self.n = self.layout(10.0, true).min(6);
        }
        if live[SL] || live[SR] {
            self.sides = true;
        } else if (live[BL] || live[BR]) && self.age[SL] >= 3.0 && self.age[SR] >= 3.0 {
            self.sides = false;
        }
        true
    }
    /// Position in the stream of channel `c` of the detected layout.
    fn from(&self, c: usize) -> usize {
        if self.n == 8 || self.n == 12 || !(BL..=SR).contains(&c) { c } else { (c & 1) + if self.sides { SL } else { BL } }
    }
}

pub struct Rack {
    pub route: Route,
    in_pos: Positions,
    out_idx: Vec<Option<usize>>,
    mix: MixEngine,
    stage: OutStage,
    ears: Option<Binaural>,
    detector: Detector,
    bus: Box<[[f32; BLOCK]; NB]>,
    src: Box<[[f32; BLOCK]; NB]>,
    mixed: Vec<[f32; BLOCK]>,
    plain: Vec<[f32; BLOCK]>,
    wet: Vec<[f32; BLOCK]>,
    out: Vec<[f32; BLOCK]>,
    noise: Noise,
    tone: Option<Tone>,
    mi: Meter,
    mo: Meter,
    rate: f64,
    silent: f64,
}
impl Rack {
    pub fn new(rate: f64, p: &Params, bypass: bool, in_pos: &[Option<usize>], out_pos: &[Option<usize>]) -> Self {
        let route = p.profile.route(out_pos.len());
        // Where each of our channels goes. Devices disagree on calling the only surrounds "side" or "back".
        let find = |c: usize| out_pos.iter().position(|p| *p == Some(c));
        let lay = layout_for(route.device);
        let out_idx = lay
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                let twin = match c {
                    SL | SR if !lay.contains(&BL) => Some(c - 2),
                    BL | BR if !lay.contains(&SL) => Some(c + 2),
                    _ => None,
                };
                find(c).or_else(|| twin.and_then(find)).or_else(|| (out_pos.get(i) == Some(&None)).then_some(i))
            })
            .collect();
        Rack {
            route,
            in_pos: in_pos.to_vec(),
            out_idx,
            mix: MixEngine::new(rate, p, route.bus, route.device, route.speakers),
            stage: OutStage::new(rate, route.device, p, bypass),
            ears: route.virtual_.then(|| Binaural::new(rate, route.bus)),
            detector: Detector::default(),
            bus: Box::new([[0.0; BLOCK]; NB]),
            src: Box::new([[0.0; BLOCK]; NB]),
            mixed: vec![[0.0; BLOCK]; route.bus],
            plain: vec![[0.0; BLOCK]; route.device],
            wet: vec![[0.0; BLOCK]; route.device],
            out: vec![[0.0; BLOCK]; route.device],
            noise: Noise::new(1),
            tone: None,
            mi: Meter::new(rate),
            mo: Meter::new(rate),
            rate,
            silent: 0.0,
        }
    }
    /// One block of interleaved input to interleaved output.
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let n_in = self.in_pos.len();
        for c in self.bus.iter_mut() {
            c.fill(0.0);
        }
        let mut n = match (self.tone, n_in) {
            (Some(Tone::Source(c)), _) => {
                self.noise.fill(&mut self.bus[c], c == LFE);
                self.detector = Detector { n: 6, ..Default::default() };
                6
            }
            _ => {
                for (i, pos) in self.in_pos.iter().enumerate() {
                    let Some(c) = *pos else { continue };
                    for (o, f) in self.bus[c].iter_mut().zip(input.chunks_exact(n_in)) {
                        // A broken programme must not poison the filters.
                        *o = if f[i].is_finite() { f[i] } else { 0.0 };
                    }
                }
                let live = self.bus.each_ref().map(|c| c.iter().any(|v| v.abs() > 1e-6));
                let dt = BLOCK as f64 / self.rate;
                self.silent = if self.detector.step(&live, n_in.max(2), dt) { 0.0 } else { self.silent + dt };
                self.detector.n
            }
        };
        if n_in == 1 && self.tone.is_none() {
            n = 1;
        }
        for (i, &c) in layout_for(n).iter().enumerate() {
            self.src[i] = self.bus[self.detector.from(c)];
        }
        self.mix.process(&self.src[..n], &mut self.mixed, &mut self.plain);
        match &mut self.ears {
            Some(e) => {
                let (w, _) = self.wet.split_first_chunk_mut::<2>().expect("headphones have two channels");
                e.process(&self.mixed, w);
            }
            None => self.wet.copy_from_slice(&self.mixed),
        }
        if let Some(Tone::Speaker(c)) = self.tone {
            for (i, &x) in layout_for(self.route.device).iter().enumerate() {
                if x == c {
                    self.noise.fill(&mut self.wet[i], c == LFE);
                } else {
                    self.wet[i].fill(0.0);
                }
                self.plain[i] = self.wet[i];
            }
        }
        self.stage.process(&self.wet, &self.plain, &mut self.out);
        output.fill(0.0);
        let n_out = output.len() / BLOCK;
        for (x, idx) in self.out.iter().zip(&self.out_idx) {
            let Some(i) = *idx else { continue };
            for (f, v) in output.chunks_exact_mut(n_out).zip(x) {
                f[i] = *v;
            }
        }
        self.mi.feed(self.src[..n].iter());
        // With headphones the interesting meters are the two ears, as in the extension's last stage.
        let lay = layout_for(self.route.bus);
        self.mo.feed(self.mixed.iter().zip(lay).filter(|(_, c)| self.route.speakers.contains(c)).map(|(x, _)| x));
    }
    pub fn status(&self) -> Status {
        Status {
            src_n: self.mix.src_n,
            kind: self.mix.kind(),
            route: self.route,
            level: self.mix.level_db(),
            input: (self.mi.vu(), self.mi.peak()),
            output: (self.mo.vu(), self.mo.peak()),
            delay_ms: None,
            silent: self.silent,
            underruns: 0,
            trouble: (0, 0, 0),
        }
    }
}

#[allow(clippy::large_enum_variant)] // boxing would mean freeing memory in the audio thread
pub enum Cmd {
    Params(Params),
    Bypass(bool),
    Tone(Option<Tone>),
    Rack(Box<Rack>),
}

/// The control side. Call from any one thread at a time.
pub struct Remote {
    tx: rtrb::Producer<Cmd>,
    trash: rtrb::Consumer<Box<Rack>>,
    status: Arc<Mutex<Option<Status>>>,
    rate: f64,
    params: Params,
    bypass: bool,
    route: Route,
    in_pos: Positions,
    out_pos: Positions,
}
impl Remote {
    fn send(&mut self, c: Cmd) {
        while self.trash.pop().is_ok() {}
        // A full queue means the device stopped asking for sound; the next restart picks up `params`.
        let _ = self.tx.push(c);
    }
    pub fn set(&mut self, p: Params) {
        self.params = p;
        let r = p.profile.route(self.out_pos.len());
        if r != self.route {
            self.route = r;
            let rack = Box::new(Rack::new(self.rate, &p, self.bypass, &self.in_pos, &self.out_pos));
            self.send(Cmd::Rack(rack));
        } else {
            self.send(Cmd::Params(p));
        }
    }
    pub fn compare(&mut self, bypass: bool) {
        self.bypass = bypass;
        self.send(Cmd::Bypass(bypass));
    }
    pub fn tone(&mut self, t: Option<Tone>) {
        self.send(Cmd::Tone(t));
    }
    pub fn status(&self) -> Option<Status> {
        *self.status.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Lives in the audio callback. Takes any number of frames, works in blocks, never allocates.
pub struct Host {
    rack: Box<Rack>,
    next: Option<Box<Rack>>,
    rx: rtrb::Consumer<Cmd>,
    trash: rtrb::Producer<Box<Rack>>,
    status: Arc<Mutex<Option<Status>>>,
    n_in: usize,
    n_out: usize,
    input: Vec<f32>,
    fill: usize,
    output: Vec<f32>,
    head: usize,
    len: usize,
    age: u32,
    ticks: u32,
    underruns: u32,
    late: Option<f64>,
    pub trouble: (u32, u32, u32),
}
const ROOM: usize = 65536; // frames
const FADE: u32 = 8; // blocks

pub fn host(rate: f64, params: Params, bypass: bool, in_pos: Positions, out_pos: Positions) -> (Remote, Host) {
    let rack = Box::new(Rack::new(rate, &params, bypass, &in_pos, &out_pos));
    let (tx, rx) = rtrb::RingBuffer::new(1024);
    let (bin, trash) = rtrb::RingBuffer::new(1024);
    let status = Arc::new(Mutex::new(None));
    let h = Host {
        next: None,
        rx,
        trash: bin,
        status: status.clone(),
        n_in: in_pos.len(),
        n_out: out_pos.len(),
        input: vec![0.0; BLOCK * in_pos.len()],
        fill: 0,
        output: vec![0.0; ROOM * out_pos.len()],
        head: 0,
        len: BLOCK, // a reserve that covers callbacks of any size
        age: 0,
        ticks: 0,
        underruns: 0,
        late: None,
        trouble: (0, 0, 0),
        rack,
    };
    (Remote { tx, trash, status, rate, params, bypass, route: h.rack.route, in_pos, out_pos }, h)
}

impl Host {
    pub fn channels(&self) -> (usize, usize) {
        (self.n_in, self.n_out)
    }
    /// Call it before each `push`, with the milliseconds the sound spends on its way to us and from us
    /// to the device. `None` while nothing plays.
    pub fn outside(&mut self, ms: Option<f64>) {
        let lag = self.fill + self.len + self.rack.mix.lag() + BLOCK; // the limiter looks one block ahead
        self.late = ms.map(|ms| {
            let now = ms + lag as f64 / self.rack.rate * 1000.0;
            // Deliveries jitter: a number that dances helps nobody. A real change shows at once.
            self.late.filter(|l| (now - l).abs() < 15.0).map_or(now, |l| l + (now - l) * 0.02)
        });
    }
    /// Frames ready to be taken with `pull`.
    pub fn ready(&self) -> usize {
        self.len
    }
    /// Frames to `push` before `frames` can be pulled.
    pub fn wants(&self, frames: usize) -> usize {
        let short = frames.saturating_sub(self.len);
        (short.div_ceil(BLOCK) * BLOCK).saturating_sub(self.fill)
    }
    pub fn push(&mut self, mut frames: &[f32]) {
        while !frames.is_empty() {
            let at = self.fill * self.n_in;
            let take = frames.len().min(self.input.len() - at);
            self.input[at..at + take].copy_from_slice(&frames[..take]);
            frames = &frames[take..];
            self.fill += take / self.n_in;
            if self.fill == BLOCK {
                self.fill = 0;
                self.block();
            }
        }
    }
    fn block(&mut self) {
        while let Ok(c) = self.rx.pop() {
            match c {
                Cmd::Params(p) => {
                    let r = self.next.as_mut().unwrap_or(&mut self.rack);
                    r.mix.set(&p);
                    r.stage.set(&p);
                }
                Cmd::Bypass(b) => self.next.as_mut().unwrap_or(&mut self.rack).stage.compare(b),
                Cmd::Tone(t) => self.next.as_mut().unwrap_or(&mut self.rack).tone = t,
                Cmd::Rack(mut r) => {
                    r.tone = self.next.as_ref().unwrap_or(&self.rack).tone;
                    if let Some(old) = self.next.replace(r) {
                        self.discard(old);
                    }
                }
            }
        }
        if self.len + BLOCK > ROOM {
            return; // nobody is pulling
        }
        let at = (self.head + self.len) % ROOM * self.n_out;
        // A rack that has just been put in place hears its input fade in. Fading its output would not do:
        // the sound field answers tens of milliseconds later, and would start with a step.
        if self.age < FADE {
            for (k, f) in self.input.chunks_exact_mut(self.n_in).enumerate() {
                let g = (self.age as f32 + k as f32 / BLOCK as f32) / FADE as f32;
                f.iter_mut().for_each(|v| *v *= g);
            }
            self.age += 1;
        }
        let mut tmp = [0.0f32; BLOCK * 32];
        let tmp = &mut tmp[..BLOCK * self.n_out];
        self.rack.process(&self.input, tmp);
        if self.next.is_some() {
            for (k, f) in tmp.chunks_exact_mut(self.n_out).enumerate() {
                let g = 1.0 - k as f32 / BLOCK as f32;
                f.iter_mut().for_each(|v| *v *= g);
            }
        }
        // `head` moves by any amount, so a block can wrap around the end.
        let first = tmp.len().min(self.output.len() - at);
        self.output[at..at + first].copy_from_slice(&tmp[..first]);
        self.output[..tmp.len() - first].copy_from_slice(&tmp[first..]);
        self.len += BLOCK;
        if let Some(r) = self.next.take() {
            let old = std::mem::replace(&mut self.rack, r);
            self.discard(old);
            self.age = 0;
        }
        self.ticks += 1;
        if self.ticks >= 12 {
            self.ticks = 0;
            if let Ok(mut s) = self.status.try_lock() {
                *s = Some(Status { underruns: self.underruns, delay_ms: self.late, trouble: self.trouble, ..self.rack.status() });
            }
        }
    }
    fn discard(&mut self, r: Box<Rack>) {
        if let Err(rtrb::PushError::Full(r)) = self.trash.push(r) {
            std::mem::forget(r); // freeing here could stall the sound; this cannot happen in practice
        }
    }
    /// Fills `out`; what is missing becomes silence. Returns whether everything was there.
    pub fn pull(&mut self, out: &mut [f32]) -> bool {
        let want = out.len() / self.n_out;
        let take = want.min(self.len);
        let gap = (want - take) * self.n_out;
        // The silence goes first, so the sound that follows stays in one piece.
        out[..gap].fill(0.0);
        for (k, f) in out[gap..].chunks_exact_mut(self.n_out).enumerate() {
            let at = (self.head + k) % ROOM * self.n_out;
            f.copy_from_slice(&self.output[at..at + self.n_out]);
        }
        self.head = (self.head + take) % ROOM;
        self.len -= take;
        if take < want {
            self.underruns = self.underruns.wrapping_add(1);
        }
        take == want
    }
}
