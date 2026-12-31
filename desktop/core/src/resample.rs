//! Joins two devices whose clocks are not the same: converts the rate and follows the drift.
use std::f64::consts::PI;

const TAPS: usize = 48;
const PHASES: usize = 256;

pub struct Follower {
    rx: rtrb::Consumer<f32>,
    n: usize,
    table: Vec<f32>,
    hist: Vec<f32>,
    pos: f64,
    base: f64,
    trim: f64,
    rate: f64,
    /// What must be left after each reading, so that a late delivery is not heard. It starts small and
    /// grows only when it proves too small: every computer gets the shortest delay it can keep up with.
    spare: f64,
    most: f64,
    /// Sound comes in packets: the largest one, and what the last reading left behind.
    packet: usize,
    left: usize,
    /// The least that was left lately, and for how long we have been looking, in seconds.
    low: f64,
    looked: f64,
    /// Seconds since we ran out.
    dry: f64,
    running: bool,
    dt: f64,
    /// A piece where the sound jumps ahead, faded so that nobody hears it. Read before the rest.
    bridge: Vec<f32>,
    crossed: usize,
    /// How many times we ran out.
    pub gaps: u32,
}
impl Follower {
    /// `rx`: interleaved frames of `n` channels at `rate_in`. `most`: the largest reserve, in frames.
    pub fn new(rx: rtrb::Consumer<f32>, n: usize, rate_in: f64, rate_out: f64, most: usize) -> Self {
        let cut = (rate_out / rate_in).min(1.0) * 0.97;
        let half = TAPS as f64 / 2.0;
        let mut table = vec![0.0f32; (PHASES + 1) * TAPS];
        for p in 0..=PHASES {
            let row = &mut table[p * TAPS..(p + 1) * TAPS];
            let mut sum = 0.0;
            for (k, v) in row.iter_mut().enumerate() {
                let d = k as f64 - (half - 1.0) - p as f64 / PHASES as f64;
                let a = PI * d * cut;
                let w = d / half;
                let w = if w.abs() >= 1.0 { 0.0 } else { 0.42 + 0.5 * (PI * w).cos() + 0.08 * (2.0 * PI * w).cos() };
                let h = w * cut * if a.abs() < 1e-9 { 1.0 } else { a.sin() / a };
                sum += h;
                *v = h as f32;
            }
            row.iter_mut().for_each(|v| *v /= sum as f32);
        }
        Follower { rx, n, table, hist: vec![0.0; TAPS * n], pos: 0.0, base: rate_in / rate_out, trim: 0.0, rate: rate_in, spare: (rate_in * 0.002).min(most as f64), most: most as f64, packet: 0, left: 0, low: f64::INFINITY, looked: 0.0, dry: f64::INFINITY, running: false, dt: 1.0 / rate_out, bridge: Vec::with_capacity((rate_in * 0.005) as usize * n), crossed: 0, gaps: 0 }
    }
    /// Current correction, as a fraction (0.0001 = 100 ppm).
    pub fn trim(&self) -> f64 {
        self.trim
    }
    /// Frames waiting to be read, and those inside the filter.
    pub fn waiting(&self) -> f64 {
        ((self.rx.slots() + self.bridge.len() - self.crossed) / self.n) as f64 + TAPS as f64 / 2.0
    }
    pub fn read(&mut self, out: &mut [f32]) {
        let n = self.n;
        let frames = out.len() / n;
        let have = (self.rx.slots() + self.bridge.len() - self.crossed) / n;
        let t = frames as f64 * self.dt;
        self.packet = self.packet.max(have.saturating_sub(self.left)).min((self.rate * 0.03) as usize);
        self.left = have;
        // Just after a packet this much must be there, for the reserve to be left when the next one comes.
        let enough = ((frames as f64 * self.base).max(self.packet as f64) + self.spare) as usize + 1;
        if !self.running {
            if have < enough {
                self.dry += t;
                out.fill(0.0);
                return;
            }
            // Out of sound for a moment only: it was late. For longer: it had stopped.
            if self.dry < 0.1 {
                self.gaps += 1;
                self.spare = (self.spare * 2.0).min(self.most);
            }
            // Start from the reserve we want, not from whatever piled up.
            self.skip(have - enough);
            (self.running, self.dry, self.low, self.looked) = (true, 0.0, f64::INFINITY, 0.0);
        } else if have > enough + (self.rate * 0.08) as usize {
            self.skip(have - enough);
            (self.low, self.looked) = (f64::INFINITY, 0.0);
        }
        // Slow control: clocks differ by some parts per million, deliveries jitter by milliseconds.
        self.low = self.low.min(have as f64 - frames as f64 * self.base);
        self.looked += t;
        if self.looked >= 1.0 {
            let extra = self.low - self.spare;
            // Much too much: jump. Running faster to catch up would take seconds and change the pitch.
            if extra > self.rate * 0.002 {
                self.jump(extra as usize);
                self.trim = 0.0;
            } else {
                self.trim = (extra / (self.rate * 4.0)).clamp(-0.001, 0.001);
            }
            (self.low, self.looked) = (f64::INFINITY, 0.0);
        }
        let step = self.base * (1.0 + self.trim);
        for f in out.chunks_exact_mut(n) {
            while self.pos >= 1.0 {
                self.pos -= 1.0;
                let len = self.hist.len();
                if self.crossed < self.bridge.len() {
                    self.hist.copy_within(n.., 0);
                    self.hist[len - n..].copy_from_slice(&self.bridge[self.crossed..self.crossed + n]);
                    self.crossed += n;
                } else if self.rx.slots() >= n {
                    self.hist.copy_within(n.., 0);
                    for v in &mut self.hist[len - n..] {
                        *v = self.rx.pop().unwrap_or(0.0);
                    }
                } else {
                    // The source went quiet or away. Let the tail ring out, then wait for a new reserve.
                    self.hist.copy_within(n.., 0);
                    self.hist[len - n..].fill(0.0);
                    self.running = false;
                }
            }
            let x = self.pos * PHASES as f64;
            let (p, r) = (x as usize, (x - x.floor()) as f32);
            let (a, b) = (&self.table[p * TAPS..(p + 1) * TAPS], &self.table[(p + 1) * TAPS..(p + 2) * TAPS]);
            f.fill(0.0);
            for (k, h) in self.hist.chunks_exact(n).enumerate() {
                let g = a[k] + (b[k] - a[k]) * r;
                for (o, v) in f.iter_mut().zip(h) {
                    *o += g * v;
                }
            }
            self.pos += step;
        }
        self.left = (self.rx.slots() + self.bridge.len() - self.crossed) / n;
    }
    fn jump(&mut self, frames: usize) {
        let (n, fade) = (self.n, self.bridge.capacity() / self.n);
        if self.crossed < self.bridge.len() || self.rx.slots() < (frames + fade) * n {
            return; // in a second, then
        }
        self.bridge.clear();
        self.crossed = 0;
        if let Ok(c) = self.rx.read_chunk((frames + fade) * n) {
            let (a, b) = c.as_slices();
            let at = |i: usize| if i < a.len() { a[i] } else { b[i - a.len()] };
            for i in 0..fade * n {
                let g = (i / n) as f32 / fade as f32;
                self.bridge.push(at(i) * (1.0 - g) + at(i + frames * n) * g);
            }
            c.commit_all();
        }
    }
    fn skip(&mut self, frames: usize) {
        if let Ok(c) = self.rx.read_chunk(frames * self.n) {
            c.commit_all();
        }
    }
}
