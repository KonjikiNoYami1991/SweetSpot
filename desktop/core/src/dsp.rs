//! Port of `lib/worklet.js`. `tests/parity.rs` compares the two sample by sample: change both together.
use crate::layout::*;
use crate::params::{Engine, Params, UpMode};
use std::f64::consts::{FRAC_1_SQRT_2 as H, PI};

pub const BLOCK: usize = 128;
type Bus = Vec<[f64; BLOCK]>;
pub type Matrix = [[f64; NB]; NB];

pub struct Fft {
    n: usize,
    cos: Vec<f64>,
    sin: Vec<f64>,
    rev: Vec<usize>,
}
impl Fft {
    pub fn new(n: usize) -> Self {
        let bits = n.trailing_zeros();
        let a = |i: usize| 2.0 * PI * i as f64 / n as f64;
        Fft {
            n,
            cos: (0..n / 2).map(|i| a(i).cos()).collect(),
            sin: (0..n / 2).map(|i| a(i).sin()).collect(),
            rev: (0..n).map(|i| i.reverse_bits() >> (usize::BITS - bits)).collect(),
        }
    }
    /// `dir`: -1 forward, +1 inverse (unscaled).
    pub fn run(&self, re: &mut [f64], im: &mut [f64], dir: f64) {
        let n = self.n;
        let (re, im) = (&mut re[..n], &mut im[..n]);
        for (i, &j) in self.rev.iter().enumerate() {
            if j > i {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut size = 2;
        while size <= n {
            let (half, step) = (size / 2, n / size);
            for s in (0..n).step_by(size) {
                let (ra, rb) = re[s..s + size].split_at_mut(half);
                let (ia, ib) = im[s..s + size].split_at_mut(half);
                for k in 0..half {
                    let (c, d) = (self.cos[k * step], dir * self.sin[k * step]);
                    let (xr, xi) = (rb[k] * c - ib[k] * d, rb[k] * d + ib[k] * c);
                    rb[k] = ra[k] - xr;
                    ib[k] = ia[k] - xi;
                    ra[k] += xr;
                    ia[k] += xi;
                }
            }
            size *= 2;
        }
    }
}

/// Frequency-domain stereo decoder. Each bin gets a position in a square field
/// (x: left..right, y: rear..front) from level balance and inter-channel coherence.
struct SoundField {
    n: usize,
    hop: usize,
    fft: Fft,
    win: Vec<f64>,
    re: Vec<f64>,
    im: Vec<f64>,
    in_l: Vec<f64>,
    in_r: Vec<f64>,
    ola: Vec<Vec<f64>>,
    sr: Vec<Vec<f64>>,
    si: Vec<Vec<f64>>,
    pl: Vec<f64>,
    pr: Vec<f64>,
    pc: Vec<f64>,
    smooth: f64,
    fill: usize,
}
impl SoundField {
    fn new(rate: f64) -> Self {
        let n = if rate > 50000.0 { 4096 } else { 2048 };
        let (hop, half) = (n / 4, n / 2 + 1);
        SoundField {
            n,
            hop,
            fft: Fft::new(n),
            win: (0..n).map(|i| (0.5 - 0.5 * (2.0 * PI * i as f64 / n as f64).cos()).sqrt()).collect(),
            re: vec![0.0; n],
            im: vec![0.0; n],
            in_l: vec![0.0; n],
            in_r: vec![0.0; n],
            ola: vec![vec![0.0; n]; NB],
            sr: vec![vec![0.0; half]; NB],
            si: vec![vec![0.0; half]; NB],
            pl: vec![0.0; half],
            pr: vec![0.0; half],
            pc: vec![0.0; half],
            smooth: (-(hop as f64) / (rate * 0.03)).exp(),
            fill: 0,
        }
    }
    fn reset(&mut self) {
        for v in [&mut self.in_l, &mut self.in_r, &mut self.pl, &mut self.pr, &mut self.pc] {
            v.fill(0.0);
        }
        for o in &mut self.ola {
            o.fill(0.0);
        }
        self.fill = 0;
    }
    fn process(&mut self, l: &[f64; BLOCK], r: &[f64; BLOCK], bus: &mut Bus, channels: &[usize], p: &Params) {
        let at = self.n - self.hop + self.fill;
        self.in_l[at..at + BLOCK].copy_from_slice(l);
        self.in_r[at..at + BLOCK].copy_from_slice(r);
        for &ch in channels {
            bus[ch].copy_from_slice(&self.ola[ch][self.fill..self.fill + BLOCK]);
        }
        self.fill += BLOCK;
        if self.fill >= self.hop {
            self.fill = 0;
            self.block(channels, p);
        }
    }
    fn block(&mut self, channels: &[usize], p: &Params) {
        let (n, hop) = (self.n, self.hop);
        for i in 0..n {
            self.re[i] = self.in_l[i] * self.win[i];
            self.im[i] = self.in_r[i] * self.win[i];
        }
        self.in_l.copy_within(hop.., 0);
        self.in_r.copy_within(hop.., 0);
        self.fft.run(&mut self.re, &mut self.im, -1.0);
        let mut has = [false; NB];
        for &c in channels {
            has[c] = true;
        }
        let (wrap, a) = (p.fs_wrap / 2.0, self.smooth);
        let (re, im) = (&self.re, &self.im);
        for k in 0..=n / 2 {
            let j = if k > 0 { n - k } else { 0 };
            let (lr, li) = (0.5 * (re[k] + re[j]), 0.5 * (im[k] - im[j]));
            let (rr, ri) = (0.5 * (im[k] + im[j]), 0.5 * (re[j] - re[k]));
            let (el, er) = (lr * lr + li * li, rr * rr + ri * ri);
            self.pl[k] = a * self.pl[k] + (1.0 - a) * el;
            self.pr[k] = a * self.pr[k] + (1.0 - a) * er;
            self.pc[k] = a * self.pc[k] + (1.0 - a) * (lr * rr + li * ri);
            let (al, ar) = (self.pl[k].sqrt(), self.pr[k].sqrt());
            let sum = al + ar;
            let (mut x, mut y, mut coh) = (0.0f64, 1.0f64, 1.0f64);
            if sum > 1e-12 {
                x = (ar - al) / sum;
                coh = (self.pc[k] / (al * ar + 1e-20)).clamp(-1.0, 1.0);
                // A hard-panned source has no usable phase: keep it in front.
                y = 1.0 - (1.0 - coh) * (1.0 - (x * x * x).abs());
            }
            if p.fs_focus != 0.0 {
                let r = x.abs().max(y.abs());
                if r > 1e-9 {
                    let nr = if p.fs_focus > 0.0 { 1.0 - (1.0 - r).max(0.0).powf(1.0 + 3.0 * p.fs_focus) } else { r * (1.0 + 0.8 * p.fs_focus) };
                    x *= nr / r;
                    y *= nr / r;
                }
            }
            if p.fs_wrap != 90.0 {
                let r = x.abs().max(y.abs());
                let deg = x.atan2(y) * 180.0 / PI;
                let m = deg.abs();
                let t = (if m <= 45.0 { m / 45.0 * wrap } else { wrap + (m - 45.0) / 135.0 * (180.0 - wrap) }) * PI / 180.0;
                let sx = t.sin() * if deg < 0.0 { -1.0 } else { 1.0 };
                let sy = t.cos();
                let e = r / sx.abs().max(sy.abs());
                x = sx * e;
                y = sy * e;
            }
            y = (1.0 - (1.0 - y - p.fs_shift) * p.fs_depth).clamp(-1.0, 1.0);

            let mut g = [0.0f64; NB];
            let (gf, mut gs, mut gb) = if !has[SL] && !has[BL] {
                (1.0, 0.0, 0.0) // 3.0 and 3.1: only the centre to find
            } else if has[SL] && has[BL] {
                let q = y.abs() * PI / 2.0;
                if y >= 0.0 { (q.sin(), q.cos(), 0.0) } else { (0.0, q.cos(), q.sin()) }
            } else {
                let t = (y + 1.0) * PI / 4.0;
                (t.sin(), t.cos(), 0.0)
            };
            if has[BL] && !has[SL] {
                gb = gs;
                gs = 0.0;
            }
            let xf = (x * p.fs_front_sep).clamp(-1.0, 1.0);
            let xr = (x * p.fs_rear_sep).clamp(-1.0, 1.0);
            let (l, r);
            let mut c = 0.0;
            if has[FC] {
                let t = xf.abs() * PI / 2.0;
                let ci = p.fs_center;
                let (cg, sg) = (t.cos(), t.sin());
                c = cg * ci;
                let spill = cg * (1.0 - ci * ci).sqrt() * H;
                l = spill + if xf < 0.0 { sg } else { 0.0 };
                r = spill + if xf > 0.0 { sg } else { 0.0 };
            } else {
                let t = (xf + 1.0) * PI / 4.0;
                l = t.cos();
                r = t.sin();
            }
            let tr = (xr + 1.0) * PI / 4.0;
            let (rl, rrg) = (tr.cos(), tr.sin());
            g[FL] = gf * l;
            g[FR] = gf * r;
            g[FC] = gf * c;
            g[SL] = gs * rl * p.up_rear;
            g[SR] = gs * rrg * p.up_rear;
            g[BL] = gb * rl * p.up_rear;
            g[BR] = gb * rrg * p.up_rear;
            if has[TFL] {
                let d = p.up_height * (1.0 - coh.abs()).max(0.0).sqrt() * 0.5;
                g[TFL] = d * rl;
                g[TBL] = d * rl;
                g[TFR] = d * rrg;
                g[TBR] = d * rrg;
            }

            // Unit phasors; total magnitude keeps the bin's energy.
            let (ml, mr, mag) = (el.sqrt() + 1e-20, er.sqrt() + 1e-20, (el + er).sqrt());
            let (ulr, uli, urr, uri) = (lr / ml * mag, li / ml * mag, rr / mr * mag, ri / mr * mag);
            let (mut cr, mut ci) = (lr + rr, li + ri);
            let mc = (cr * cr + ci * ci).sqrt() + 1e-20;
            cr *= mag / mc;
            ci *= mag / mc;
            for &ch in channels {
                if ch == LFE {
                    continue;
                }
                let (a, b) = if ch == FC { (cr, ci) } else if ch & 1 == 1 { (urr, uri) } else { (ulr, uli) };
                self.sr[ch][k] = g[ch] * a;
                self.si[ch][k] = g[ch] * b;
            }
        }
        let mut list = [0usize; NB];
        let mut len = 0;
        for &c in channels {
            if c != LFE {
                list[len] = c;
                len += 1;
            }
        }
        for q in (0..len).step_by(2) {
            self.inverse(list[q], if q + 1 < len { Some(list[q + 1]) } else { None });
        }
    }
    fn inverse(&mut self, a: usize, b: Option<usize>) {
        let (n, hop) = (self.n, self.hop);
        for k in 0..=n / 2 {
            let edge = k == 0 || k == n / 2;
            let xr = self.sr[a][k];
            let xi = if edge { 0.0 } else { self.si[a][k] };
            let yr = b.map_or(0.0, |b| self.sr[b][k]);
            let yi = if edge { 0.0 } else { b.map_or(0.0, |b| self.si[b][k]) };
            self.re[k] = xr - yi;
            self.im[k] = xi + yr;
            if !edge {
                self.re[n - k] = xr + yi;
                self.im[n - k] = yr - xi;
            }
        }
        self.fft.run(&mut self.re, &mut self.im, 1.0);
        let s = 0.5 / n as f64; // sqrt-Hann twice at 75 % overlap sums to 2
        for (ch, buf) in [(Some(a), &self.re), (b, &self.im)] {
            let Some(ch) = ch else { continue };
            let o = &mut self.ola[ch];
            o.copy_within(hop.., 0);
            o[n - hop..].fill(0.0);
            for i in 0..n {
                o[i] += buf[i] * self.win[i] * s;
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}
impl Biquad {
    fn set(&mut self, low: bool, f: f64, rate: f64) {
        let w = 2.0 * PI * f / rate;
        let (c, al) = (w.cos(), w.sin() * H);
        let a0 = 1.0 + al;
        let k = if low { 1.0 - c } else { 1.0 + c };
        self.b0 = k / 2.0 / a0;
        self.b2 = self.b0;
        self.b1 = if low { k } else { -k } / a0;
        self.a1 = -2.0 * c / a0;
        self.a2 = (1.0 - al) / a0;
    }
    #[inline]
    fn run(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = if y.abs() < 1e-25 { 0.0 } else { y };
        y
    }
}
#[derive(Clone, Copy, Default)]
struct Lr4(Biquad, Biquad);
impl Lr4 {
    fn set(&mut self, low: bool, f: f64, rate: f64) {
        self.0.set(low, f, rate);
        self.1.set(low, f, rate);
    }
    #[inline]
    fn run(&mut self, x: f64) -> f64 {
        let y = self.0.run(x);
        self.1.run(y)
    }
}

fn other(c: usize) -> Option<usize> {
    match c {
        BL => Some(SL),
        BR => Some(SR),
        SL => Some(BL),
        SR => Some(BR),
        _ => None,
    }
}
/// No speaker for this channel, not even the other pair of surrounds standing free.
fn lost(c: usize, src: &[usize], dst: &[usize]) -> bool {
    !dst.contains(&c) && !other(c).is_some_and(|o| dst.contains(&o) && !src.contains(&o))
}

struct Fold {
    front: f64,
    center: f64,
    rear: f64,
    lfe: f64,
    invert: bool,
    height: f64,
}
impl From<&Params> for Fold {
    fn from(p: &Params) -> Self {
        Fold { front: p.down_front, center: p.down_center, rear: p.down_rear, lfe: p.down_lfe, invert: p.down_invert, height: p.up_height }
    }
}
/// The untouched programme, for comparison: a plain standard downmix, or the source as it is.
const PLAIN: Fold = Fold { front: 1.0, center: H, rear: H, lfe: 0.0, invert: false, height: 0.0 };

/// bus (12) -> target speakers coefficients
fn fit_matrix(src_n: usize, dst: &[usize], p: &Fold, spread: bool) -> Matrix {
    let src = layout_for(src_n);
    let mut m = [[0.0; NB]; NB];
    let in_dst = |c: usize| dst.contains(&c);
    let in_src = |c: usize| src.contains(&c);
    if src_n == 1 {
        // mono arrives on FC; feed both fronts unless a centre exists
        if in_dst(FC) {
            m[FC][FC] += 1.0;
        } else {
            m[FL][FC] += 1.0;
            m[FR][FC] += 1.0;
        }
        return m;
    }
    let folds = src.iter().any(|&c| lost(c, src, dst));
    let rs = if p.invert { -1.0 } else { 1.0 };
    for &c in src {
        if in_dst(c) {
            m[c][c] += if folds && (c == FL || c == FR) { p.front } else { 1.0 };
            continue;
        }
        let right = c & 1;
        let front = if right == 1 { FR } else { FL };
        match c {
            FC => {
                m[FL][FC] += p.center;
                m[FR][FC] += p.center;
            }
            LFE => {
                m[FL][LFE] += p.lfe;
                m[FR][LFE] += p.lfe;
            }
            FL | FR => m[FC][c] += 0.5,
            BL | BR | SL | SR => {
                let alt = other(c).unwrap();
                if in_dst(alt) {
                    m[alt][c] += if in_src(alt) { H } else { 1.0 };
                } else {
                    m[front][c] += rs * p.rear;
                }
            }
            _ => {
                let (sur, back) = (SL + right, BL + right);
                let to = if c <= TFR { front } else if in_dst(sur) { sur } else if in_dst(back) { back } else { front };
                m[to][c] += H * if to == front { p.rear } else { 1.0 };
            }
        }
    }
    if dst.len() == 1 {
        for i in 0..NB {
            m[FC][i] = if i == FC { p.center } else { 0.5 * (m[FL][i] + m[FR][i]) };
        }
    }
    // Multichannel source on a bigger layout: spread the surrounds to the speakers it does not feed.
    if spread && src_n >= 4 {
        if in_src(SL) && !in_src(BL) && in_dst(BL) {
            m[SL][SL] = H;
            m[BL][SL] = H;
            m[SR][SR] = H;
            m[BR][SR] = H;
        }
        if in_dst(TFL) && !in_src(TFL) {
            let s = if in_src(SL) { SL } else { BL };
            let g = p.height * 0.5;
            m[TFL][FL] += g;
            m[TFR][FR] += g;
            m[TBL][s] += g;
            m[TBR][s + 1] += g;
        }
    }
    m
}
fn normalize_rows(m: &mut Matrix, src: &[usize]) {
    let top = m.iter().map(|row| src.iter().map(|&c| row[c].abs()).sum::<f64>()).fold(1.0, f64::max);
    if top > 1.0 {
        for v in m.iter_mut().flatten() {
            *v /= top;
        }
    }
}

/// Loudness of one block as in ITU-R BS.1770: K-weighting, surrounds +1.5 dB, no LFE.
pub struct Loudness {
    ch: Vec<Option<(f64, Biquad, Biquad)>>,
}
impl Loudness {
    pub fn new(rate: f64, layout: &[usize]) -> Self {
        let mut pre = Biquad::default();
        let (k, q) = ((PI * 1681.974450955533 / rate).tan(), 0.7071752369554196);
        let v = 10f64.powf(3.999843853973347 / 20.0);
        let (b, a0) = (v.powf(0.4996667741545416), 1.0 + k / q + k * k);
        pre.b0 = (v + b * k / q + k * k) / a0;
        pre.b1 = 2.0 * (k * k - v) / a0;
        pre.b2 = (v - b * k / q + k * k) / a0;
        pre.a1 = 2.0 * (k * k - 1.0) / a0;
        pre.a2 = (1.0 - k / q + k * k) / a0;
        let mut low = Biquad::default();
        let (k, q) = ((PI * 38.13547087602444 / rate).tan(), 0.5003270373238773);
        let a0 = 1.0 + k / q + k * k;
        low.b0 = 1.0;
        low.b1 = -2.0;
        low.b2 = 1.0;
        low.a1 = 2.0 * (k * k - 1.0) / a0;
        low.a2 = (1.0 - k / q + k * k) / a0;
        Loudness { ch: layout.iter().map(|&c| (c != LFE).then_some((if (BL..=SR).contains(&c) { 1.41 } else { 1.0 }, pre, low))).collect() }
    }
    /// Channels in layout order. Returns the weighted mean square.
    pub fn block<'a, T: Copy + Into<f64> + 'a>(&mut self, chans: impl Iterator<Item = &'a [T]>) -> f64 {
        let mut e = 0.0;
        for (f, x) in self.ch.iter_mut().zip(chans) {
            let Some((w, a, b)) = f else { continue };
            let mut s = 0.0;
            for &v in x {
                let v = b.run(a.run(v.into()));
                s += v * v;
            }
            e += *w * s / x.len() as f64;
        }
        e
    }
}
pub fn lufs(e: f64) -> f64 {
    -0.691 + 10.0 * (e + 1e-12).log10()
}

/// Slow gain that brings programmes to the same loudness. See `Leveler` in `lib/worklet.js`.
struct Leveler {
    dt: f64,
    db: f64,
    age: f64,
    slow: f64,
    fast: f64,
    under: f64,
    peak: f64,
}
impl Leveler {
    fn new(rate: f64) -> Self {
        Leveler { dt: BLOCK as f64 / rate, db: 0.0, age: 0.0, slow: 0.0, fast: 0.0, under: 0.0, peak: 0.0 }
    }
    fn fresh(&mut self) {
        (self.age, self.slow, self.fast, self.under, self.peak) = (0.0, 0.0, 0.0, 0.0, 0.0);
    }
    fn step(&mut self, e: f64, peak: f64, target: f64, max: f64) -> f64 {
        let dt = self.dt;
        self.peak = peak.max(self.peak * 10f64.powf(-dt / 20.0 * 1.5)); // 1.5 dB/s
        if lufs(e) < -60.0 {
            return self.db; // silence says nothing about the programme
        }
        self.fast += (e - self.fast) * (dt / 0.8).max(dt / (self.age + dt));
        self.under = if lufs(self.fast) < lufs(self.slow) - 10.0 { self.under + dt } else { 0.0 };
        if self.under == 0.0 || self.under > 8.0 {
            self.slow += (e - self.slow) * (dt / 15.0).max(dt / (self.age + dt));
        }
        self.age += dt;
        let mut want = target - lufs(self.slow).max(lufs(self.fast) - 6.0);
        want = want.min(max).max(-18.0);
        if want > 0.0 {
            want = want.min((-1.0 - 20.0 * (self.peak + 1e-9).log10()).max(0.0));
        }
        if self.age < 0.4 && want > self.db {
            return self.db;
        }
        let (up, down) = (if self.age < 4.0 { 6.0 } else { 1.5 } * dt, 10.0 * dt);
        self.db += (want - self.db).min(up).max(-down);
        self.db
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Kind {
    #[default]
    Pass,
    Upmix,
    Downmix,
    Matrix,
}
impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Pass => "pass",
            Kind::Upmix => "upmix",
            Kind::Downmix => "downmix",
            Kind::Matrix => "matrix",
        }
    }
}

const HELD: usize = 8192;
const LINE: usize = 16384;

pub struct MixEngine {
    rate: f64,
    pub src_n: usize,
    plain_n: usize,
    map: &'static [usize],
    pub dst: Vec<usize>,
    front: bool,
    loud: Loudness,
    level: Leveler,
    lev: f64,
    held: Vec<Vec<f32>>,
    held_at: usize,
    src: Bus,
    bus: Bus,
    fit: Bus,
    field: SoundField,
    lp: [Lr4; NB],
    hp: [Lr4; NB],
    dly: Vec<Vec<f32>>,
    dp: usize,
    cur: Option<Matrix>,
    goal: Matrix,
    plain: Matrix,
    vol: Option<f64>,
    p: Params,
    upmix: bool,
    lag: usize,
    pub kind: Kind,
}
impl MixEngine {
    pub fn new(rate: f64, p: &Params, out_n: usize, plain_n: usize, speakers: &[usize]) -> Self {
        let map = layout_for(out_n);
        let dst: Vec<usize> = map.iter().copied().filter(|c| speakers.contains(c)).collect();
        let mk = || vec![[0.0; BLOCK]; NB];
        let mut e = MixEngine {
            rate,
            src_n: 0,
            plain_n,
            map,
            front: !dst.iter().any(|&c| c == FC || other(c).is_some()), // nothing to spread to but a subwoofer
            loud: Loudness::new(rate, &dst),
            dst,
            level: Leveler::new(rate),
            lev: 1.0,
            held: vec![vec![0.0; HELD]; plain_n],
            held_at: 0,
            src: mk(),
            bus: mk(),
            fit: mk(),
            field: SoundField::new(rate),
            lp: Default::default(),
            hp: Default::default(),
            dly: vec![vec![0.0; LINE]; NB],
            dp: 0,
            cur: None,
            goal: [[0.0; NB]; NB],
            plain: [[0.0; NB]; NB],
            vol: None,
            p: *p,
            upmix: false,
            lag: 0,
            kind: Kind::Pass,
        };
        e.set(p);
        e
    }
    pub fn set(&mut self, p: &Params) {
        self.p = *p;
        for f in &mut self.lp {
            f.set(true, p.bass_freq, self.rate);
        }
        for f in &mut self.hp {
            f.set(false, p.bass_freq, self.rate);
        }
        self.plan();
    }
    /// Another programme starts.
    pub fn fresh(&mut self) {
        self.level.fresh();
    }
    /// Gain in dB of the constant-volume stage, when it is on.
    pub fn level_db(&self) -> Option<f64> {
        self.p.level_on.then_some(self.level.db)
    }
    /// Delay of the processing, in samples.
    pub fn lag(&self) -> usize {
        self.lag
    }
    fn plan(&mut self) {
        let p = &self.p;
        let n = if self.src_n > 0 { self.src_n } else { 2 };
        let dst = &self.dst[..];
        self.upmix = p.engine == Engine::Mixer && n <= 2 && dst.len() > 2 && p.up_mode != UpMode::Off;
        let mut m = [[0.0; NB]; NB];
        if p.engine == Engine::Matrix {
            for &o in dst {
                m[o][..8].copy_from_slice(&p.matrix[o]);
            }
            if p.matrix_normalize {
                normalize_rows(&mut m, layout_for(if n == 1 { 2 } else { n }));
            }
        } else if self.upmix {
            for (o, row) in m.iter_mut().enumerate() {
                row[o] = 1.0;
            }
        } else {
            m = fit_matrix(n, dst, &p.into(), p.up_mode != UpMode::Off);
            if p.normalize {
                normalize_rows(&mut m, layout_for(n));
            }
        }
        self.goal = m;
        if self.plain_n > 0 {
            let mut q = fit_matrix(n, if self.plain_n == self.map.len() { dst } else { layout_for(self.plain_n) }, &PLAIN, false);
            if n == 1 {
                q = [[0.0; NB]; NB];
                q[FL][FC] = 1.0;
                q[FR][FC] = 1.0;
            }
            self.plain = q;
        }
        self.lag = if self.upmix && p.up_mode == UpMode::FreeSurround && !self.front { self.field.n } else { 0 };
        if self.cur.is_none() {
            self.cur = Some(m);
        }
        let grows = p.engine == Engine::Mixer && p.up_mode != UpMode::Off && n >= 4 && dst.len() > n && dst.len() >= 8;
        self.kind = if self.upmix || grows {
            Kind::Upmix
        } else if p.engine == Engine::Matrix {
            Kind::Matrix
        } else if n > 1 && layout_for(n).iter().any(|&c| lost(c, layout_for(n), dst)) {
            Kind::Downmix
        } else {
            Kind::Pass
        };
    }
    /// `input`: channels in the layout of their count. `output`: `out_n` channels, `plain`: `plain_n` channels.
    pub fn process(&mut self, input: &[[f32; BLOCK]], output: &mut [[f32; BLOCK]], plain: &mut [[f32; BLOCK]]) {
        let cnt = input.len();
        if cnt > 0 && cnt != self.src_n {
            self.src_n = cnt;
            self.field.reset();
            self.cur = None;
            self.plan();
        }
        let p = self.p;
        for b in &mut self.src {
            b.fill(0.0);
        }
        let wide = |d: &mut [f64; BLOCK], s: &[f32; BLOCK]| d.iter_mut().zip(s).for_each(|(d, s)| *d = *s as f64);
        if cnt > 0 {
            for (x, &c) in input.iter().zip(layout_for(cnt)) {
                wide(&mut self.src[c], x);
            }
            if cnt == 1 && (p.engine == Engine::Matrix || self.upmix) {
                wide(&mut self.src[FL], &input[0]);
                wide(&mut self.src[FR], &input[0]);
                self.src[FC].fill(0.0);
            }
        }
        if !plain.is_empty() {
            self.dry(plain);
        }
        if self.upmix {
            for b in &mut self.bus {
                b.fill(0.0);
            }
            self.expand();
        }
        let n = BLOCK as f64;
        let mix_in = if self.upmix { &self.bus } else { &self.src };
        let cur = self.cur.as_mut().unwrap();
        for &o in &self.dst {
            let b = &mut self.fit[o];
            b.fill(0.0);
            for i in 0..NB {
                let (a, goal) = (cur[o][i], self.goal[o][i]);
                let z = a + (goal - a) * 0.2;
                cur[o][i] = if (goal - z).abs() < 1e-6 { goal } else { z };
                if a == 0.0 && z == 0.0 {
                    continue;
                }
                let d = (z - a) / n;
                for (k, (b, s)) in b.iter_mut().zip(&mix_in[i]).enumerate() {
                    *b += s * (a + d * k as f64);
                }
            }
        }
        if p.engine == Engine::Mixer {
            self.width();
            if self.dst.contains(&LFE) {
                self.sub();
            }
            self.delay();
        }
        if p.level_on {
            self.even();
        } else if self.lev != 1.0 {
            self.level.db = 0.0;
            self.level.fresh();
            self.ramp(1.0);
        }
        let v = 10f64.powf(p.volume / 20.0);
        let v0 = self.vol.unwrap_or(v);
        let vol = v0 + (v - v0) * 0.2;
        self.vol = Some(vol);
        let d = (vol - v0) / n;
        for (o, &c) in output.iter_mut().zip(self.map) {
            if !self.dst.contains(&c) {
                o.fill(0.0);
                continue;
            }
            for (k, (o, b)) in o.iter_mut().zip(&self.fit[c]).enumerate() {
                *o = (b * (v0 + d * k as f64)) as f32;
            }
        }
    }
    /// Same delay as the processed sound, so switching between the two does not skip.
    fn dry(&mut self, plain: &mut [[f32; BLOCK]]) {
        let map = layout_for(plain.len());
        for ((o, q), &c) in plain.iter_mut().zip(&mut self.held).zip(map) {
            let row = &self.plain[c];
            for k in 0..BLOCK {
                let mut x = 0.0;
                for i in 0..NB {
                    if row[i] != 0.0 {
                        x += row[i] * self.src[i][k];
                    }
                }
                q[(self.held_at + k) & (HELD - 1)] = x as f32;
                o[k] = q[(self.held_at + k + HELD - self.lag) & (HELD - 1)];
            }
        }
        self.held_at = (self.held_at + BLOCK) & (HELD - 1);
    }
    fn even(&mut self) {
        let fit = &self.fit;
        let peak = self.dst.iter().flat_map(|&c| fit[c].iter()).fold(0.0f64, |m, v| m.max(v.abs()));
        let e = self.loud.block(self.dst.iter().map(|&c| &fit[c][..]));
        let db = self.level.step(e, peak, self.p.level_target, self.p.level_max);
        self.ramp(10f64.powf(db / 20.0));
    }
    fn ramp(&mut self, goal: f64) {
        let a = self.lev;
        let z = if (goal - a).abs() < 1e-5 { goal } else { a + (goal - a) * 0.2 };
        let d = (z - a) / BLOCK as f64;
        self.lev = z;
        for &c in &self.dst {
            for (k, b) in self.fit[c].iter_mut().enumerate() {
                *b *= a + d * k as f64;
            }
        }
    }
    fn expand(&mut self) {
        let p = &self.p;
        let (l, r) = (&self.src[FL], &self.src[FR]);
        let bus = &mut self.bus;
        if self.front {
            bus[FL] = *l;
            bus[FR] = *r;
            return;
        }
        if p.up_mode == UpMode::FreeSurround {
            self.field.process(l, r, bus, &self.dst, p);
            return;
        }
        let has = |c: usize| self.dst.contains(&c);
        let inv = if p.up_invert { -1.0 } else { 1.0 };
        let split = if has(SL) && has(BL) { H } else { 1.0 };
        let (fc, sl, bl, tfl) = (has(FC), has(SL), has(BL), has(TFL));
        for k in 0..BLOCK {
            let (l, r) = (l[k], r[k]);
            let mid = (l + r) * 0.5;
            let (mut rl, mut rr) = if p.up_mode == UpMode::Copy {
                (l, r)
            } else {
                let s = (l - r) * 0.5;
                (s + p.front_in_rear * l, -s + p.front_in_rear * r)
            };
            rl *= p.up_rear;
            rr *= p.up_rear * inv;
            bus[FL][k] = l + p.rear_in_front * rl;
            bus[FR][k] = r + p.rear_in_front * rr;
            if fc {
                bus[FC][k] = mid * p.up_center;
            }
            if sl {
                bus[SL][k] = rl * split;
                bus[SR][k] = rr * split;
            }
            if bl {
                bus[BL][k] = rl * split;
                bus[BR][k] = rr * split;
            }
            if tfl {
                let h = p.up_height * 0.5;
                bus[TFL][k] = rl * h;
                bus[TBL][k] = rl * h;
                bus[TFR][k] = rr * h;
                bus[TBR][k] = rr * h;
            }
        }
    }
    fn width(&mut self) {
        let w = self.p.width;
        if w == 1.0 {
            return;
        }
        for k in 0..BLOCK {
            let (l, r) = (self.fit[FL][k], self.fit[FR][k]);
            let (m, s) = ((l + r) * 0.5, (l - r) * 0.5 * w);
            self.fit[FL][k] = m + s;
            self.fit[FR][k] = m - s;
        }
    }
    fn sub(&mut self) {
        let p = &self.p;
        let mut lfe = self.fit[LFE];
        if !p.use_sub {
            for k in 0..BLOCK {
                let x = lfe[k] * p.down_lfe;
                self.fit[FL][k] += x;
                self.fit[FR][k] += x;
            }
            self.fit[LFE].fill(0.0);
            return;
        }
        for v in &mut lfe {
            *v *= p.sub_volume;
        }
        if p.bass_redir {
            for &c in &self.dst {
                if c == LFE {
                    continue;
                }
                for (b, l) in self.fit[c].iter_mut().zip(&mut lfe) {
                    *l += self.lp[c].run(*b) * p.sub_volume;
                    let y = self.hp[c].run(*b);
                    if !p.sat_intact {
                        *b = y;
                    }
                }
            }
        } else if self.upmix && p.sub_up_volume > 0.0 {
            for (k, l) in lfe.iter_mut().enumerate() {
                *l += self.lp[LFE].run((self.src[FL][k] + self.src[FR][k]) * H) * p.sub_up_volume;
            }
        }
        self.fit[LFE] = lfe;
    }
    fn delay(&mut self) {
        let d = (self.p.rear_delay * self.rate / 1000.0).round() as usize;
        for c in [BL, BR, SL, SR] {
            if !self.dst.contains(&c) {
                continue;
            }
            let q = &mut self.dly[c];
            for (k, b) in self.fit[c].iter_mut().enumerate() {
                let w = (self.dp + k) & (LINE - 1);
                q[w] = *b as f32;
                *b = q[(w + LINE - d) & (LINE - 1)] as f64;
            }
        }
        self.dp = (self.dp + BLOCK) & (LINE - 1);
    }
}

/// Linked peak limiter, one block of look-ahead, never exceeds the ceiling.
struct Limiter {
    on: bool,
    prev: Vec<[f32; BLOCK]>,
    need: f64,
    edge: f64,
    rise: f64,
}
const CEIL: f64 = 0.977;
impl Limiter {
    fn process(&mut self, input: &[[f32; BLOCK]], output: &mut [[f32; BLOCK]]) {
        let peak = input.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs() as f64));
        let need = if self.on && peak > CEIL { CEIL / peak } else { 1.0 };
        let end = self.need.min(need).min(self.edge * self.rise);
        let d = (end - self.edge) / BLOCK as f64;
        for ((o, p), x) in output.iter_mut().zip(&mut self.prev).zip(input) {
            for i in 0..BLOCK {
                o[i] = (p[i] as f64 * (self.edge + d * i as f64)) as f32;
            }
            *p = *x;
        }
        self.need = need;
        self.edge = end;
    }
}

/// Last stage before the speakers: comparison with the plain sound at equal loudness, then speaker
/// calibration, then the limiter.
pub struct OutStage {
    rate: f64,
    map: &'static [usize],
    lim: Limiter,
    lw: Loudness,
    ld: Loudness,
    ew: f64,
    ed: f64,
    age: f64,
    peak: f64,
    bypass: bool,
    b: f64,
    share: f64,
    hold: f64,
    m: Option<f64>,
    buf: Vec<[f32; BLOCK]>,
    line: Vec<Vec<f32>>,
    at: usize,
    gain: [f64; NB],
    late: [f64; NB],
    goal_g: [f64; NB],
    goal_d: [f64; NB],
}
impl OutStage {
    pub fn new(rate: f64, channels: usize, p: &Params, bypass: bool) -> Self {
        let map = layout_for(channels);
        let mut s = OutStage {
            rate,
            map,
            lim: Limiter { on: true, prev: vec![[0.0; BLOCK]; channels], need: 1.0, edge: 1.0, rise: 10f64.powf(0.05 * BLOCK as f64 / rate / 0.01) },
            lw: Loudness::new(rate, map),
            ld: Loudness::new(rate, map),
            ew: 0.0,
            ed: 0.0,
            age: 0.0,
            peak: 0.0,
            bypass,
            b: if bypass { 1.0 } else { 0.0 },
            share: 1.0,
            hold: if bypass { 30.0 } else { 0.0 },
            m: None,
            buf: vec![[0.0; BLOCK]; channels],
            line: vec![vec![0.0; LINE]; channels],
            at: 0,
            gain: [1.0; NB],
            late: [0.0; NB],
            goal_g: [1.0; NB],
            goal_d: [0.0; NB],
        };
        s.set(p);
        s.gain = s.goal_g;
        s.late = s.goal_d;
        s
    }
    pub fn set(&mut self, p: &Params) {
        self.lim.on = p.limiter;
        for (i, &c) in self.map.iter().enumerate() {
            let [db, ms] = p.calibration[c];
            self.goal_g[i] = 10f64.powf(db / 20.0);
            self.goal_d[i] = (ms * self.rate / 1000.0).round();
        }
    }
    pub fn compare(&mut self, bypass: bool) {
        if bypass != self.bypass {
            self.bypass = bypass;
            self.hold = 30.0;
        }
    }
    /// Gain that makes the plain sound as loud as the processed one.
    fn matched(&self) -> f64 {
        if self.ed > 1e-10 && self.ew > 1e-10 {
            (self.ew / self.ed).sqrt().clamp(1.0 / 16.0, 16.0)
        } else {
            1.0
        }
    }
    pub fn process(&mut self, wet: &[[f32; BLOCK]], dry: &[[f32; BLOCK]], output: &mut [[f32; BLOCK]]) {
        let n = BLOCK as f64;
        let dt = n / self.rate;
        let w = self.lw.block(wet.iter().map(|c| &c[..]));
        let d = self.ld.block(dry.iter().map(|c| &c[..]));
        if lufs(d) > -60.0 && lufs(w) > -70.0 {
            let a = (dt / 4.0).max(dt / (self.age + dt));
            self.ew += (w - self.ew) * a;
            self.ed += (d - self.ed) * a;
            self.age += dt;
        }
        let peak = dry.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs() as f64));
        self.peak = peak.max(self.peak * 10f64.powf(-dt / 20.0));
        let m = self.matched();
        // If the plain sound would clip at that gain, lower both while the listener is comparing.
        self.hold = if self.bypass { 30.0 } else { (self.hold - dt).max(0.0) };
        let goal = if self.hold > 0.0 { (CEIL / (self.peak * m + 1e-9)).min(1.0) } else { 1.0 };
        let s0 = self.share;
        let s1 = if goal < s0 { s0 + (goal - s0) * 0.3 } else { goal.min(s0 * 10f64.powf(dt / 20.0)) };
        self.share = s1;
        let (b0, step) = (self.b, n / (self.rate * 0.03));
        let b1 = if self.bypass { (b0 + step).min(1.0) } else { (b0 - step).max(0.0) };
        self.b = b1;
        let m0 = self.m.unwrap_or(m);
        self.m = Some(m);
        for c in 0..self.buf.len() {
            let (x, y, z, q) = (&wet[c], &dry[c], &mut self.buf[c], &mut self.line[c]);
            let g0 = self.gain[c];
            let g1 = g0 + (self.goal_g[c] - g0) * 0.2;
            self.gain[c] = g1;
            let (mut late, to) = (self.late[c], self.goal_d[c]);
            for i in 0..BLOCK {
                let t = i as f64 / n;
                let (b, s) = (b0 + (b1 - b0) * t, s0 + (s1 - s0) * t);
                let plain = if b != 0.0 { y[i] as f64 * b * (m0 + (m - m0) * t) } else { 0.0 };
                q[(self.at + i) & (LINE - 1)] = (s * (x[i] as f64 * (1.0 - b) + plain)) as f32;
                if late != to {
                    let e: f64 = to - late;
                    late = if e.abs() < 0.05 { to } else { late + e.signum() * 0.05 };
                }
                let f = late.floor();
                let r = late - f;
                let p = self.at + i + LINE - f as usize;
                let v = q[p & (LINE - 1)] as f64;
                let v = if r != 0.0 { v * (1.0 - r) + q[(p - 1) & (LINE - 1)] as f64 * r } else { v };
                z[i] = (v * (g0 + (g1 - g0) * t)) as f32;
            }
            self.late[c] = late;
        }
        self.at = (self.at + BLOCK) & (LINE - 1);
        self.lim.process(&self.buf, output);
    }
}

/// Per-channel meter. `vu`: RMS with VU ballistics (99 % of a step in 300 ms), scaled so a full-scale
/// sine reads 0 dBFS. `peak`: instant attack, 20 dB/s release. Values are linear.
pub struct Meter {
    a: f64,
    fall: f64,
    ms: [f64; NB],
    peak: [f64; NB],
}
impl Meter {
    pub fn new(rate: f64) -> Self {
        let n = BLOCK as f64;
        Meter { a: 1.0 - (-n / (rate * 0.3 / 100f64.ln())).exp(), fall: 10f64.powf(-n / rate), ms: [0.0; NB], peak: [0.0; NB] }
    }
    pub fn feed<'a>(&mut self, mut chans: impl Iterator<Item = &'a [f32; BLOCK]>) {
        for c in 0..NB {
            let (mut s, mut m) = (0.0f64, 0.0f64);
            if let Some(x) = chans.next() {
                for &v in x {
                    let v = v as f64;
                    s += v * v;
                    m = m.max(v.abs());
                }
            }
            self.ms[c] += self.a * (s / BLOCK as f64 - self.ms[c]);
            self.peak[c] = m.max(self.peak[c] * self.fall);
        }
    }
    pub fn vu(&self) -> [f32; NB] {
        self.ms.map(|v| (2.0 * v).sqrt() as f32)
    }
    pub fn peak(&self) -> [f32; NB] {
        self.peak.map(|v| v as f32)
    }
}
