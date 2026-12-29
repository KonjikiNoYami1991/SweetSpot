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
    target: f64,
    level: f64,
    running: bool,
    dt: f64,
}
impl Follower {
    /// `rx`: interleaved frames of `n` channels at `rate_in`. `target`: frames to keep in reserve.
    pub fn new(rx: rtrb::Consumer<f32>, n: usize, rate_in: f64, rate_out: f64, target: usize) -> Self {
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
        Follower { rx, n, table, hist: vec![0.0; TAPS * n], pos: 0.0, base: rate_in / rate_out, trim: 0.0, target: target as f64, level: target as f64, running: false, dt: 1.0 / rate_out }
    }
    /// Current correction, as a fraction (0.0001 = 100 ppm).
    pub fn trim(&self) -> f64 {
        self.trim
    }
    pub fn read(&mut self, out: &mut [f32]) {
        let n = self.n;
        let frames = out.len() / n;
        let have = self.rx.slots() / n;
        if !self.running {
            if (have as f64) < self.target {
                out.fill(0.0);
                return;
            }
            // Start from the reserve we want, not from whatever piled up.
            self.skip(have - self.target as usize);
            self.running = true;
            self.level = self.target;
        } else if have as f64 > self.target * 4.0 + frames as f64 * self.base {
            self.skip(have - self.target as usize);
            self.level = self.target;
        }
        // Slow control: clocks differ by some parts per million, callbacks jitter by milliseconds.
        let t = frames as f64 * self.dt;
        self.level += (self.rx.slots() as f64 / n as f64 - self.level) * (t / 2.0).min(1.0);
        self.trim = ((self.level - self.target) / self.target * 0.004).clamp(-0.005, 0.005);
        let step = self.base * (1.0 + self.trim);
        for f in out.chunks_exact_mut(n) {
            while self.pos >= 1.0 {
                self.pos -= 1.0;
                let len = self.hist.len();
                if self.rx.slots() >= n {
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
    }
    fn skip(&mut self, frames: usize) {
        if let Ok(c) = self.rx.read_chunk(frames * self.n) {
            c.commit_all();
        }
    }
}
