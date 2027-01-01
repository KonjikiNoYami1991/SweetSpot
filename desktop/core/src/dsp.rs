//! Port of `lib/worklet.js`. `tests/parity.rs` compares the two sample by sample: change both together.
use crate::layout::*;
use crate::params::{DownMode, Engine, Params, UpMode};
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

/// A short list of channels that lives on the stack.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct List {
    at: [usize; NB],
    len: usize,
}
impl List {
    fn push(&mut self, c: usize) {
        self.at[self.len] = c;
        self.len += 1;
    }
    fn of(it: impl Iterator<Item = usize>) -> Self {
        let mut l = List::default();
        it.for_each(|c| l.push(c));
        l
    }
}
impl std::ops::Deref for List {
    type Target = [usize];
    fn deref(&self) -> &[usize] {
        &self.at[..self.len]
    }
}

type Spectra = Vec<Vec<f64>>;
fn spectra(n: usize, len: usize) -> Spectra {
    vec![vec![0.0; len]; n]
}

/// Everything that happens in the frequency domain, in one pass: decoding a pair of channels into more
/// (primary/ambient analysis from level balance and inter-channel coherence), then folding channels
/// that have no speaker into those that have one without letting them cancel or pile up.
struct Field {
    n: usize,
    /// Length of what is written, and the delay.
    s: usize,
    hop: usize,
    fft: Fft,
    win: Vec<f64>,
    wout: Vec<f64>,
    re: Vec<f64>,
    im: Vec<f64>,
    input: Spectra,
    ola: Spectra,
    /// The source.
    xr: Spectra,
    xi: Spectra,
    /// Decoded channels.
    yr: Spectra,
    yi: Spectra,
    /// One folded speaker.
    zr: Vec<f64>,
    zi: Vec<f64>,
    /// Statistics of the front pair and of the surround pair.
    pl: Spectra,
    pr: Spectra,
    pc: Spectra,
    es: Spectra,
    ev: Spectra,
    cr: Spectra,
    ci: Spectra,
    /// Decorrelation of each added pair of speakers.
    dr: Spectra,
    di: Spectra,
    smooth: f64,
    slow: f64,
    fill: usize,
}
impl Field {
    fn new(rate: f64) -> Self {
        let n = if rate > 50000.0 { 4096 } else { 2048 };
        // Looking far back costs no delay, only looking ahead does. So the window that reads the sound is long
        // and leans to the present, and the one that writes covers just the last hundredth of a second.
        let s = n / 4;
        let (hop, half) = (s / 2, n / 2 + 1);
        let bell = |i: usize, n: usize| (0.5 - 0.5 * (2.0 * PI * i as f64 / n as f64).cos()).sqrt();
        let win: Vec<f64> = (0..n).map(|i| if i < n - s / 2 { bell(i, 2 * (n - s / 2)) } else { bell(i + s - n, s) }).collect();
        // Read and written, a sound passes under a plain Hann window, and those add up to a constant.
        let wout = (0..s).map(|i| bell(i, s).powi(2) / win[n - s + i]).collect();
        let (mut dr, mut di) = (spectra(3, half), spectra(3, half));
        // The same ambience from two pairs of speakers would collapse into a point between them. Each added
        // pair gets its own smooth all-pass: 0 to 5 ms of group delay, wandering with frequency.
        for (q, (speed, at)) in [(0.5, 0.0), (0.71, 2.1), (0.93, 4.2)].into_iter().enumerate() {
            let mut ph = 0.0f64;
            for k in 0..half {
                let erb = 21.4 * (1.0 + 0.00437 * k as f64 * rate / n as f64).log10();
                dr[q][k] = ph.cos();
                di[q][k] = -ph.sin();
                ph += 2.0 * PI * rate / n as f64 * 0.0025 * (1.0 + (2.0 * PI * speed * erb + at).sin());
            }
        }
        Field {
            n,
            hop,
            fft: Fft::new(n),
            s,
            win,
            wout,
            re: vec![0.0; n],
            im: vec![0.0; n],
            input: spectra(NB, n),
            ola: spectra(NB, s),
            xr: spectra(NB, half),
            xi: spectra(NB, half),
            yr: spectra(NB, half),
            yi: spectra(NB, half),
            zr: vec![0.0; half],
            zi: vec![0.0; half],
            pl: spectra(2, half),
            pr: spectra(2, half),
            pc: spectra(2, half),
            es: spectra(4 * NB, half),
            ev: spectra(4 * NB, half),
            cr: spectra(4 * NB, half),
            ci: spectra(4 * NB, half),
            dr,
            di,
            smooth: (-(hop as f64) / (rate * 0.03)).exp(),
            slow: (-(hop as f64) / (rate * 0.1)).exp(),
            fill: 0,
        }
    }
    fn reset(&mut self) {
        for list in [&mut self.input, &mut self.ola, &mut self.pl, &mut self.pr, &mut self.pc, &mut self.es, &mut self.ev, &mut self.cr, &mut self.ci] {
            for b in list {
                b.fill(0.0);
            }
        }
        self.fill = 0;
    }
    /// Reads the source channels from `src`, writes the channels in `t.outs` to `out`.
    fn process(&mut self, src: &Bus, out: &mut Bus, t: &Plan, m: &Matrix, p: &Params) {
        let at = self.n - self.hop + self.fill;
        for &c in t.ins.iter() {
            self.input[c][at..at + BLOCK].copy_from_slice(&src[c]);
        }
        for &c in t.outs.iter() {
            out[c].copy_from_slice(&self.ola[c][self.fill..self.fill + BLOCK]);
        }
        self.fill += BLOCK;
        if self.fill >= self.hop {
            self.fill = 0;
            self.block(t, m, p);
        }
    }
    fn block(&mut self, t: &Plan, m: &Matrix, p: &Params) {
        for q in t.ins.chunks(2) {
            self.forward(q[0], q.get(1).copied());
        }
        if t.front {
            self.decode(t, p);
        }
        if let Some(c) = t.rear {
            self.divide(c, t, p);
        }
        for q in t.outs.chunks(2) {
            for (i, &o) in q.iter().enumerate() {
                let folded = t.folds.iter().position(|&f| f == o);
                if let Some(slot) = folded {
                    self.fold(o, slot, t, &m[o]);
                }
                self.pack(o, folded.is_some(), i == 0);
            }
            self.inverse(q[0], q.get(1).copied());
        }
    }
    fn forward(&mut self, a: usize, b: Option<usize>) {
        let (n, hop) = (self.n, self.hop);
        for i in 0..n {
            self.re[i] = self.input[a][i] * self.win[i];
            self.im[i] = b.map_or(0.0, |b| self.input[b][i] * self.win[i]);
        }
        for c in [Some(a), b].into_iter().flatten() {
            self.input[c].copy_within(hop.., 0);
        }
        self.fft.run(&mut self.re, &mut self.im, -1.0);
        let (re, im) = (&self.re, &self.im);
        for k in 0..=n / 2 {
            let j = if k > 0 { n - k } else { 0 };
            self.xr[a][k] = 0.5 * (re[k] + re[j]);
            self.xi[a][k] = 0.5 * (im[k] - im[j]);
            if let Some(b) = b {
                self.xr[b][k] = 0.5 * (im[k] + im[j]);
                self.xi[b][k] = 0.5 * (re[j] - re[k]);
            }
        }
    }
    /// Balance and coherence of a pair, smoothed over 30 ms.
    #[inline]
    fn pair(&mut self, q: usize, k: usize, (lr, li): (f64, f64), (rr, ri): (f64, f64)) -> (f64, f64) {
        let a = self.smooth;
        let ease = |v: &mut f64, to: f64| {
            *v = a * *v + (1.0 - a) * to;
            *v
        };
        let pl = ease(&mut self.pl[q][k], lr * lr + li * li);
        let pr = ease(&mut self.pr[q][k], rr * rr + ri * ri);
        let pc = ease(&mut self.pc[q][k], lr * rr + li * ri);
        let (al, ar) = (pl.sqrt(), pr.sqrt());
        let sum = al + ar;
        if sum > 1e-12 { ((ar - al) / sum, (pc / (al * ar + 1e-20)).clamp(-1.0, 1.0)) } else { (0.0, 1.0) }
    }
    /// The front pair becomes front, centre, surrounds and ceiling. Each bin gets a position in a square
    /// field (x: left..right, y: rear..front).
    fn decode(&mut self, t: &Plan, p: &Params) {
        let wrap = p.fs_wrap / 2.0;
        for k in 0..=self.n / 2 {
            let (lr, li, rr, ri) = (self.xr[FL][k], self.xi[FL][k], self.xr[FR][k], self.xi[FR][k]);
            let (el, er) = (lr * lr + li * li, rr * rr + ri * ri);
            let (mut x, coh) = self.pair(0, k, (lr, li), (rr, ri));
            // A hard-panned source has no usable phase: keep it in front.
            let mut y = 1.0 - (1.0 - coh) * (1.0 - (x * x * x).abs());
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
                let a = deg.abs();
                let w = (if a <= 45.0 { a / 45.0 * wrap } else { wrap + (a - 45.0) / 135.0 * (180.0 - wrap) }) * PI / 180.0;
                let sx = w.sin() * if deg < 0.0 { -1.0 } else { 1.0 };
                let sy = w.cos();
                let e = r / sx.abs().max(sy.abs());
                x = sx * e;
                y = sy * e;
            }
            y = (1.0 - (1.0 - y - p.fs_shift) * p.fs_depth).clamp(-1.0, 1.0);

            let (mut gf, mut gs, mut gb) = (1.0, 0.0, 0.0);
            if t.side || t.back {
                let w = (y + 1.0) * PI / 4.0;
                gf = w.sin();
                gs = w.cos();
                if !t.side {
                    gb = gs;
                    gs = 0.0;
                } else if t.back {
                    // what is behind goes to the backs; ambience has no direction, all four share it
                    let v = (-y).max((1.0 - coh.abs()) * 0.5).max(0.0) * PI / 2.0;
                    gb = gs * v.sin();
                    gs *= v.cos();
                }
            }
            let xf = (x * p.fs_front_sep).clamp(-1.0, 1.0);
            let xr = (x * p.fs_rear_sep).clamp(-1.0, 1.0);
            let (l, r);
            let mut c = 0.0;
            if t.centre {
                let w = xf.abs() * PI / 2.0;
                let ci = p.fs_center;
                let (cg, sg) = (w.cos(), w.sin());
                c = cg * ci;
                let spill = cg * (1.0 - ci * ci).sqrt() * H;
                l = spill + if xf < 0.0 { sg } else { 0.0 };
                r = spill + if xf > 0.0 { sg } else { 0.0 };
            } else {
                let w = (xf + 1.0) * PI / 4.0;
                l = w.cos();
                r = w.sin();
            }
            let tr = (xr + 1.0) * PI / 4.0;
            let (rl, rrg) = (tr.cos(), tr.sin());
            let d = if t.top { p.up_height * (1.0 - coh.abs()).max(0.0).sqrt() * 0.5 } else { 0.0 };

            // Unit phasors; total magnitude keeps the bin's energy.
            let (ml, mr, mag) = (el.sqrt() + 1e-20, er.sqrt() + 1e-20, (el + er).sqrt());
            let (ulr, uli, urr, uri) = (lr / ml * mag, li / ml * mag, rr / mr * mag, ri / mr * mag);
            let (yr, yi) = (&mut self.yr, &mut self.yi);
            let mut put = |c: usize, a: f64, b: f64| {
                yr[c][k] = a * ulr;
                yi[c][k] = a * uli;
                yr[c + 1][k] = b * urr;
                yi[c + 1][k] = b * uri;
            };
            if t.stage {
                put(FL, gf * l, gf * r);
            }
            if t.side {
                put(SL, gs * rl * p.up_rear, gs * rrg * p.up_rear);
            }
            if t.back {
                put(BL, gb * rl * p.up_rear, gb * rrg * p.up_rear);
            }
            if t.top {
                put(TFL, d * rl, d * rrg);
                if !matches!(t.pair, Pair::One(_)) {
                    put(TBL, d * rl, d * rrg);
                }
            }
            if t.centre {
                let (cr, ci) = (lr + rr, li + ri);
                let w = gf * c * mag / ((cr * cr + ci * ci).sqrt() + 1e-20);
                self.yr[FC][k] = w * cr;
                self.yi[FC][k] = w * ci;
            }
            if t.back && t.side {
                self.spread(0, k, BL);
            }
            if t.top {
                self.spread(1, k, TFL);
                if !matches!(t.pair, Pair::One(_)) {
                    self.spread(2, k, TBL);
                }
            }
        }
    }
    #[inline]
    fn spread(&mut self, q: usize, k: usize, c: usize) {
        let (a, b) = (self.dr[q][k], self.di[q][k]);
        for c in [c, c + 1] {
            let (r, i) = (self.yr[c][k], self.yi[c][k]);
            self.yr[c][k] = r * a - i * b;
            self.yi[c][k] = r * b + i * a;
        }
    }
    /// The only pair of surrounds becomes sides and backs, and the rear of the ceiling. What the two have in
    /// common belongs behind the listener, what sits in one of them stays at that side, ambience goes to both.
    fn divide(&mut self, c: usize, t: &Plan, p: &Params) {
        for k in 0..=self.n / 2 {
            let (l, r) = ((self.xr[c][k], self.xi[c][k]), (self.xr[c + 1][k], self.xi[c + 1][k]));
            let (x, coh) = self.pair(1, k, l, r);
            let (yr, yi) = (&mut self.yr, &mut self.yi);
            let mut put = |c: usize, g: f64| {
                yr[c][k] = g * l.0;
                yi[c][k] = g * l.1;
                yr[c + 1][k] = g * r.0;
                yi[c + 1][k] = g * r.1;
            };
            if t.split {
                let w = (0.5 + 0.5 * coh) * (1.0 - (x * x * x).abs()) * PI / 2.0;
                put(SL, w.cos());
                put(BL, w.sin());
            }
            if t.top {
                put(TBL, p.up_height * (1.0 - coh.abs()).max(0.0).sqrt() * 0.5);
            }
            if t.split {
                self.spread(0, k, BL);
            }
            if t.top {
                self.spread(2, k, TBL);
            }
        }
    }
    /// Adds the channels of one matrix row one after the other. What a channel has in common with the sum so
    /// far is turned into phase with it, so nothing cancels, and the level is set so that powers add up.
    /// Unrelated channels come out exactly as from the plain matrix.
    fn fold(&mut self, o: usize, slot: usize, t: &Plan, row: &[f64; NB]) {
        let half = self.n / 2 + 1;
        let a = self.slow;
        let mut step = 0;
        for c in std::iter::once(o).chain((0..NB).filter(|&c| c != o)) {
            let g = row[c];
            if g == 0.0 {
                continue;
            }
            let (xr, xi) = if t.made[c] { (&self.yr[c][..half], &self.yi[c][..half]) } else { (&self.xr[c][..half], &self.xi[c][..half]) };
            let (zr, zi) = (&mut self.zr[..half], &mut self.zi[..half]);
            if step == 0 {
                for k in 0..half {
                    zr[k] = g * xr[k];
                    zi[k] = g * xi[k];
                }
                step = 1;
                continue;
            }
            let at = (slot * 8 + step) % (4 * NB);
            step += 1;
            let (es, ev) = (&mut self.es[at][..half], &mut self.ev[at][..half]);
            let (cr, ci) = (&mut self.cr[at][..half], &mut self.ci[at][..half]);
            for k in 0..half {
                let (sr, si, vr, vi) = (zr[k], zi[k], g * xr[k], g * xi[k]);
                es[k] = a * es[k] + (1.0 - a) * (sr * sr + si * si);
                ev[k] = a * ev[k] + (1.0 - a) * (vr * vr + vi * vi);
                cr[k] = a * cr[k] + (1.0 - a) * (vr * sr + vi * si);
                ci[k] = a * ci[k] + (1.0 - a) * (vi * sr - vr * si);
                let (e, v, pr, pi) = (es[k], ev[k], cr[k], ci[k]);
                let c2 = (pr * pr + pi * pi) / (e * v + 1e-30);
                if c2 <= 0.3 || e < 1e-20 {
                    zr[k] = sr + vr; // chance likeness of unrelated sounds
                    zi[k] = si + vi;
                    continue;
                }
                let s = ((c2 - 0.3) / 0.7).min(1.0).sqrt();
                let w = s / c2.sqrt() / e;
                let (hr, hi) = (pr * w, pi * w);
                let h = (hr * hr + hi * hi).sqrt() - hr;
                let gain = ((e + v) / (e + v + 2.0 * s * (e * v).sqrt())).sqrt();
                zr[k] = gain * (sr + vr + h * sr + hi * si);
                zi[k] = gain * (si + vi + h * si - hi * sr);
            }
        }
    }
    /// Two real signals share one transform.
    fn pack(&mut self, o: usize, folded: bool, first: bool) {
        let n = self.n;
        let (r, i) = if folded { (&self.zr, &self.zi) } else { (&self.yr[o], &self.yi[o]) };
        let (re, im) = (&mut self.re, &mut self.im);
        for k in 0..=n / 2 {
            let edge = k == 0 || k == n / 2;
            let (a, b) = (r[k], if edge { 0.0 } else { i[k] });
            if first {
                re[k] = a;
                im[k] = b;
                if !edge {
                    re[n - k] = a;
                    im[n - k] = -b;
                }
            } else {
                re[k] -= b;
                im[k] += a;
                if !edge {
                    re[n - k] += b;
                    im[n - k] += a;
                }
            }
        }
    }
    fn inverse(&mut self, a: usize, b: Option<usize>) {
        let (n, s, hop) = (self.n, self.s, self.hop);
        self.fft.run(&mut self.re, &mut self.im, 1.0);
        let g = 2.0 * hop as f64 / s as f64 / n as f64;
        for (ch, buf) in [(Some(a), &self.re), (b, &self.im)] {
            let Some(ch) = ch else { continue };
            let o = &mut self.ola[ch];
            o.copy_within(hop.., 0);
            o[s - hop..].fill(0.0);
            for i in 0..s {
                o[i] += buf[n - s + i] * self.wout[i] * g;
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
}
impl From<&Params> for Fold {
    fn from(p: &Params) -> Self {
        Fold { front: p.down_front, center: p.down_center, rear: p.down_rear, lfe: p.down_lfe, invert: p.down_invert }
    }
}
/// The untouched programme, for comparison: a plain standard downmix, or the source as it is.
const PLAIN: Fold = Fold { front: 1.0, center: H, rear: H, lfe: 0.0, invert: false };

/// channels (12) -> target speakers coefficients
fn fit_matrix(src: &[usize], dst: &[usize], p: &Fold) -> Matrix {
    let mut m = [[0.0; NB]; NB];
    let in_dst = |c: usize| dst.contains(&c);
    let in_src = |c: usize| src.contains(&c);
    if src.len() == 1 {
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

/// The surrounds a source brings along.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pair {
    None,
    One(usize),
    Both,
}
/// What has to happen between a source layout and the speakers. Depends on both, never on one alone.
#[derive(Clone, Copy, Debug)]
struct Plan {
    n: usize,
    twin: bool,
    src: &'static [usize],
    pair: Pair,
    engine: Engine,
    mode: UpMode,
    centre: bool,
    side: bool,
    back: bool,
    split: bool,
    top: bool,
    low: bool,
    /// The front pair itself changes.
    stage: bool,
    made: [bool; NB],
    folds: List,
    front: bool,
    rear: Option<usize>,
    quick: bool,
    outs: List,
    ins: List,
    kind: Kind,
}
impl Plan {
    /// Whether going from one to the other changes only levels.
    fn like(&self, o: &Plan) -> bool {
        (self.n, self.engine, self.mode, self.folds, self.outs) == (o.n, o.engine, o.mode, o.folds, o.outs)
    }
}
fn plan(n: usize, p: &Params, dst: &[usize]) -> (Plan, Matrix) {
    let mixer = p.engine == Engine::Mixer;
    let up = mixer && p.up_mode != UpMode::Off;
    let has = |c: usize| dst.contains(&c);
    let real = layout_for(n);
    let twin = n == 1 && (!mixer || (up && dst.len() > 2)); // mono as two equal fronts
    let src = if twin { layout_for(2) } else { real };
    let from = |c: usize| src.contains(&c);
    let pair = match (from(SL), from(BL)) {
        (true, true) => Pair::Both,
        (true, false) => Pair::One(SL),
        (false, true) => Pair::One(BL),
        _ => Pair::None,
    };
    let can = up && from(FL);
    let one = matches!(pair, Pair::One(_));
    let centre = can && has(FC) && !from(FC);
    let side = can && pair == Pair::None && has(SL);
    let back = can && pair == Pair::None && has(BL);
    let split = can && one && has(SL) && has(BL);
    let top = can && has(TFL) && !from(TFL);
    let low = can && has(LFE) && !from(LFE);
    let stage = centre || side || back;
    let mut add = [false; NB];
    for (on, list) in [(centre, &[FC][..]), (side, &[SL, SR]), (back, &[BL, BR]), (split, &[SL, SR, BL, BR]), (top, &[TFL, TFR, TBL, TBR])] {
        if on {
            list.iter().for_each(|&c| add[c] = true);
        }
    }
    let adds = add.contains(&true);
    let mut made = add;
    made[FL] |= stage;
    made[FR] |= stage;
    let all = List::of((0..NB).filter(|&c| from(c) || add[c]));
    let mut m = [[0.0; NB]; NB];
    if !mixer {
        for &o in dst {
            m[o][..8].copy_from_slice(&p.matrix[o]);
        }
        if p.matrix_normalize {
            normalize_rows(&mut m, src);
        }
    } else {
        m = fit_matrix(if n == 1 && !twin { real } else { &all }, dst, &p.into());
        if p.normalize {
            normalize_rows(&mut m, &all);
        }
    }
    let fine = p.up_mode == UpMode::FreeSurround;
    let used = |o: usize| m[o].iter().filter(|v| **v != 0.0).count();
    let folds = List::of(dst.iter().copied().filter(|&o| mixer && p.down_mode == DownMode::Adaptive && o != LFE && used(o) > 1));
    let front = fine && (stage || top);
    let rear = match pair {
        Pair::One(c) if fine && (split || top) => Some(c),
        _ => None,
    };
    let quick = !fine && adds;
    let outs = List::of(dst.iter().copied().filter(|&o| folds.contains(&o) || (fine && made[o])));
    let need = |c: usize| (front && c <= FR) || rear.is_some_and(|r| c == r || c == r + 1) || folds.iter().any(|&o| m[o][c] != 0.0);
    let ins = List::of(all.iter().copied().filter(|&c| need(c) && (from(c) || quick)));
    if !fine {
        made = [false; NB]; // made before the transform, so read like any other channel
    }
    let kind = if !mixer {
        Kind::Matrix
    } else if adds && dst.len() > src.len() {
        Kind::Upmix
    } else if n > 1 && src.iter().any(|&c| lost(c, src, dst)) {
        Kind::Downmix
    } else if adds || low {
        Kind::Upmix
    } else {
        Kind::Pass
    };
    let t = Plan { n, twin, src, pair, engine: p.engine, mode: p.up_mode, centre, side, back, split, top, low, stage, made, folds, front, rear, quick, outs, ins, kind };
    (t, m)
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

fn bus() -> Bus {
    vec![[0.0; BLOCK]; NB]
}
/// From the channels of one source layout to the speakers. The engine owns two and crossfades between
/// them when the source changes.
struct Path {
    field: Field,
    dst: Vec<usize>,
    plain_n: usize,
    plain_to: Vec<usize>,
    t: Plan,
    goal: Matrix,
    cur: Option<Matrix>,
    plain: Matrix,
    p: Params,
    lag: usize,
    src: Bus,
    bus: Bus,
    whole: Bus,
    out: Bus,
    fit: Bus,
    low: [f64; BLOCK],
    ring: Vec<Vec<f64>>,
    dry: Vec<[f32; BLOCK]>,
    held: Vec<Vec<f32>>,
    at: usize,
}
impl Path {
    fn new(rate: f64, p: &Params, dst: &[usize], plain_n: usize, plain_to: &[usize]) -> Self {
        let (t, goal) = plan(2, p, dst);
        Path {
            field: Field::new(rate),
            dst: dst.to_vec(),
            plain_n,
            plain_to: plain_to.to_vec(),
            t,
            goal,
            cur: None,
            plain: [[0.0; NB]; NB],
            p: *p,
            lag: 0,
            src: bus(),
            bus: bus(),
            whole: bus(),
            out: bus(),
            fit: bus(),
            low: [0.0; BLOCK],
            ring: vec![vec![0.0; HELD]; NB + 1],
            dry: vec![[0.0; BLOCK]; plain_n],
            held: vec![vec![0.0; HELD]; plain_n],
            at: 0,
        }
    }
    fn reset(&mut self) {
        self.field.reset();
        self.cur = None;
        self.at = 0;
        self.ring.iter_mut().for_each(|b| b.fill(0.0));
        self.held.iter_mut().for_each(|b| b.fill(0.0));
    }
    fn set(&mut self, (t, m): (Plan, Matrix), p: &Params) {
        self.t = t;
        self.goal = m;
        self.p = *p;
        self.lag = if t.outs.is_empty() { 0 } else { self.field.s };
        self.cur.get_or_insert(m);
        if self.plain_n > 0 {
            self.plain = fit_matrix(layout_for(t.n), &self.plain_to, &PLAIN);
            if t.n == 1 {
                self.plain = [[0.0; NB]; NB];
                self.plain[FL][FC] = 1.0;
                self.plain[FR][FC] = 1.0;
            }
        }
    }
    /// `g0` to `g1`: fade of the input. The sound field answers late, so fading its output would not do.
    fn process(&mut self, input: &[[f32; BLOCK]], g0: f64, g1: f64) {
        let (t, map) = (self.t, layout_for(input.len()));
        let own = layout_for(t.n);
        let n = BLOCK as f64;
        for &c in own {
            let b = &mut self.src[c];
            let at = |c: usize| map.iter().position(|&x| x == c).filter(|&i| i < input.len());
            let mut i = at(c).or_else(|| other(c).filter(|o| !own.contains(o)).and_then(at));
            // The path that fades out must not notice that the source has changed to or from mono.
            if input.len() == 1 && t.n > 1 {
                i = (c <= FR).then_some(0);
            }
            if t.n == 1 && input.len() > 1 {
                for k in 0..BLOCK {
                    b[k] = 0.5 * (input[0][k] as f64 + input[1][k] as f64) + i.map_or(0.0, |i| input[i][k] as f64);
                }
            } else if let Some(i) = i {
                b.iter_mut().zip(&input[i]).for_each(|(b, x)| *b = *x as f64);
            } else {
                b.fill(0.0);
            }
            if g0 != 1.0 {
                for (k, b) in b.iter_mut().enumerate() {
                    *b *= g0 + (g1 - g0) * k as f64 / n;
                }
            }
        }
        if self.plain_n > 0 {
            self.compare();
        }
        if t.twin {
            self.bus[FL] = self.src[FC];
            self.bus[FR] = self.src[FC];
        } else {
            for &c in t.src {
                self.bus[c] = self.src[c];
            }
        }
        self.low.fill(0.0);
        if t.low {
            for k in 0..BLOCK {
                self.low[k] = (self.bus[FL][k] + self.bus[FR][k]) * H + if t.src.contains(&FC) { self.bus[FC][k] } else { 0.0 };
            }
        }
        if t.quick {
            self.expand();
        }
        if self.lag > 0 {
            // Everything waits for the sound field, the bass included.
            let (at, lag) = (self.at, self.lag);
            let late = |ring: &mut [f64], b: &mut [f64; BLOCK]| {
                for (k, b) in b.iter_mut().enumerate() {
                    let w = (at + k) & (HELD - 1);
                    ring[w] = *b;
                    *b = ring[(w + HELD - lag) & (HELD - 1)];
                }
            };
            for &c in t.ins.iter() {
                self.whole[c] = self.bus[c];
            }
            for c in 0..NB {
                if t.src.contains(&c) || t.quick {
                    late(&mut self.ring[c], &mut self.bus[c]);
                }
            }
            late(&mut self.ring[NB], &mut self.low);
            self.field.process(&self.whole, &mut self.out, &t, &self.goal, &self.p);
        }
        self.at = (self.at + BLOCK) & (HELD - 1);
        let cur = self.cur.get_or_insert(self.goal);
        for &o in &self.dst {
            let b = &mut self.fit[o];
            let done = t.folds.contains(&o);
            let made = !done && t.outs.contains(&o);
            if done {
                *b = self.out[o];
            } else {
                b.fill(0.0);
            }
            for i in 0..NB {
                let (a, goal) = (cur[o][i], self.goal[o][i]);
                let z = a + (goal - a) * 0.2;
                cur[o][i] = if (goal - z).abs() < 1e-6 { goal } else { z };
                if done || (a == 0.0 && z == 0.0) {
                    continue;
                }
                let s = if made && i == o { &self.out[o] } else { &self.bus[i] };
                let d = (z - a) / n;
                for (k, (b, s)) in b.iter_mut().zip(s).enumerate() {
                    *b += s * (a + d * k as f64);
                }
            }
        }
    }
    /// Same delay as the processed sound, so switching between the two does not skip.
    fn compare(&mut self) {
        let map = layout_for(self.plain_n);
        for ((o, q), &c) in self.dry.iter_mut().zip(&mut self.held).zip(map) {
            let row = &self.plain[c];
            for k in 0..BLOCK {
                let mut x = 0.0;
                for i in 0..NB {
                    if row[i] != 0.0 {
                        x += row[i] * self.src[i][k];
                    }
                }
                q[(self.at + k) & (HELD - 1)] = x as f32;
                o[k] = q[(self.at + k + HELD - self.lag) & (HELD - 1)];
            }
        }
    }
    /// The simple modes, without delay: copies, or the difference between the two channels.
    fn expand(&mut self) {
        let (t, p, bus) = (&self.t, &self.p, &mut self.bus);
        let copy = p.up_mode == UpMode::Copy;
        let inv = if p.up_invert { -1.0 } else { 1.0 };
        let split = if t.side && t.back { H } else { 1.0 };
        let h = p.up_height * 0.5;
        for k in 0..BLOCK {
            let (l, r) = (bus[FL][k], bus[FR][k]);
            let s = (l - r) * 0.5;
            let rl = if copy { l } else { s + p.front_in_rear * l } * p.up_rear;
            let rr = if copy { r } else { -s + p.front_in_rear * r } * p.up_rear * inv;
            if t.stage {
                bus[FL][k] = l + p.rear_in_front * rl;
                bus[FR][k] = r + p.rear_in_front * rr;
            }
            if t.centre {
                bus[FC][k] = (l + r) * 0.5 * p.up_center;
            }
            if t.side {
                bus[SL][k] = rl * split;
                bus[SR][k] = rr * split;
            }
            if t.back {
                bus[BL][k] = rl * split;
                bus[BR][k] = rr * split;
            }
            if t.top {
                (bus[TFL][k], bus[TBL][k]) = (rl * h, rl * h);
                (bus[TFR][k], bus[TBR][k]) = (rr * h, rr * h);
            }
            if let (Pair::One(c), true) = (t.pair, t.split || t.top) {
                let (a, b) = (bus[c][k], bus[c + 1][k]);
                let d = (a - b) * 0.5;
                if t.split {
                    (bus[SL][k], bus[BL][k]) = (a * H, a * H);
                    (bus[SR][k], bus[BR][k]) = (b * H, b * H);
                }
                if t.top {
                    bus[TBL][k] = if copy { a } else { d + p.front_in_rear * a } * h;
                    bus[TBR][k] = if copy { b } else { -d + p.front_in_rear * b } * h;
                }
            }
        }
    }
}

const FADE: f64 = 8.0; // blocks

pub struct MixEngine {
    rate: f64,
    pub src_n: usize,
    map: &'static [usize],
    pub dst: Vec<usize>,
    loud: Loudness,
    level: Leveler,
    lev: f64,
    path: Box<Path>,
    old: Box<Path>,
    /// Blocks since the source changed, while the old path is still heard.
    age: Option<f64>,
    want: Option<(Plan, Matrix)>,
    playing: bool,
    fit: Bus,
    low: [f64; BLOCK],
    lp: [Lr4; NB],
    hp: [Lr4; NB],
    dly: Vec<Vec<f32>>,
    dp: usize,
    vol: Option<f64>,
    p: Params,
}
impl MixEngine {
    pub fn new(rate: f64, p: &Params, out_n: usize, plain_n: usize, speakers: &[usize]) -> Self {
        let map = layout_for(out_n);
        let dst: Vec<usize> = map.iter().copied().filter(|c| speakers.contains(c)).collect();
        let to = if plain_n == map.len() { &dst[..] } else { layout_for(plain_n) };
        let path = || Box::new(Path::new(rate, p, &dst, plain_n, to));
        let mut e = MixEngine {
            rate,
            src_n: 0,
            map,
            loud: Loudness::new(rate, &dst),
            level: Leveler::new(rate),
            lev: 1.0,
            path: path(),
            old: path(),
            age: None,
            want: None,
            playing: false,
            fit: bus(),
            low: [0.0; BLOCK],
            lp: Default::default(),
            hp: Default::default(),
            dly: vec![vec![0.0; LINE]; NB],
            dp: 0,
            vol: None,
            p: *p,
            dst,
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
        self.want = Some(plan(if self.src_n > 0 { self.src_n } else { 2 }, p, &self.dst));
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
        self.path.lag
    }
    pub fn kind(&self) -> Kind {
        self.path.t.kind
    }
    /// Takes the wanted plan into use: at once if only levels change, else through the other path.
    fn follow(&mut self) {
        let Some(w) = self.want else { return };
        if !self.playing {
            self.path.reset();
        } else if !w.0.like(&self.path.t) {
            if self.age.is_some() {
                return; // one change at a time
            }
            std::mem::swap(&mut self.path, &mut self.old);
            self.path.reset();
            self.age = Some(0.0);
        }
        self.path.set(w, &self.p);
        self.want = None;
    }
    /// `input`: channels in the layout of their count. `output`: `out_n` channels, `plain`: `plain_n` channels.
    pub fn process(&mut self, input: &[[f32; BLOCK]], output: &mut [[f32; BLOCK]], plain: &mut [[f32; BLOCK]]) {
        let cnt = input.len();
        if cnt > 0 && cnt != self.src_n {
            self.src_n = cnt;
            self.want = Some(plan(cnt, &self.p, &self.dst));
        }
        self.follow();
        self.playing |= cnt > 0;
        let p = self.p;
        let n = BLOCK as f64;
        let ramp = |t: f64| (t / FADE).clamp(0.0, 1.0);
        let a = self.age.unwrap_or(FADE);
        self.path.process(input, ramp(a), ramp(a + 1.0));
        for &c in &self.dst {
            self.fit[c] = self.path.fit[c];
        }
        self.low = self.path.low;
        if self.age.is_some() {
            // The old path plays on until the new one answers.
            let from = self.path.lag as f64 / n;
            let (z0, z1) = (1.0 - ramp(a - from), 1.0 - ramp(a + 1.0 - from));
            self.old.process(input, 1.0, 1.0);
            let g = |k: usize| z0 + (z1 - z0) * k as f64 / n;
            let mix = |b: &mut [f64; BLOCK], x: &[f64; BLOCK]| b.iter_mut().zip(x).enumerate().for_each(|(k, (b, x))| *b += x * g(k));
            for &c in &self.dst {
                mix(&mut self.fit[c], &self.old.fit[c]);
            }
            mix(&mut self.low, &self.old.low);
            for (b, x) in self.path.dry.iter_mut().zip(&self.old.dry) {
                b.iter_mut().zip(x).enumerate().for_each(|(k, (b, x))| *b = (*b as f64 + *x as f64 * g(k)) as f32);
            }
            self.age = (a + 1.0 < from + FADE).then_some(a + 1.0);
        }
        plain.copy_from_slice(&self.path.dry[..plain.len()]);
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
        } else if p.sub_up_volume > 0.0 {
            // bass for a source without a subwoofer channel
            for (l, low) in lfe.iter_mut().zip(&self.low) {
                *l += self.lp[LFE].run(*low) * p.sub_up_volume;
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
    /// Delay on everything, in samples: fading from `sync` to `sync_to`, `x` of the way there.
    sync: usize,
    sync_to: usize,
    goal_s: usize,
    x: f64,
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
            // The longest delays: 300 ms for the lips, 30 ms of calibration.
            line: vec![vec![0.0; ((rate * 0.34) as usize).next_power_of_two()]; channels],
            at: 0,
            gain: [1.0; NB],
            late: [0.0; NB],
            goal_g: [1.0; NB],
            goal_d: [0.0; NB],
            sync: 0,
            sync_to: 0,
            goal_s: 0,
            x: 1.0,
        };
        s.set(p);
        (s.sync, s.sync_to) = (s.goal_s, s.goal_s);
        s.gain = s.goal_g;
        s.late = s.goal_d;
        s
    }
    pub fn set(&mut self, p: &Params) {
        self.lim.on = p.limiter;
        self.goal_s = (p.sync_delay * self.rate / 1000.0).round() as usize;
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
        // A delay for the lips can jump by a lot: fade to the new place instead of stretching the sound.
        if self.x >= 1.0 {
            self.sync = self.sync_to;
            if self.goal_s != self.sync {
                (self.sync_to, self.x) = (self.goal_s, 0.0);
            }
        }
        let (sa, sb, x0) = (self.sync, self.sync_to, self.x);
        let x1 = if sa == sb { 1.0 } else { (x0 + n / (self.rate * 0.02)).min(1.0) };
        self.x = x1;
        let size = self.line[0].len();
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
                q[(self.at + i) & (size - 1)] = (s * (x[i] as f64 * (1.0 - b) + plain)) as f32;
                if late != to {
                    let e: f64 = to - late;
                    late = if e.abs() < 0.05 { to } else { late + e.signum() * 0.05 };
                }
                let f = late.floor();
                let r = late - f;
                let read = |sync: usize| {
                    let p = self.at + i + size - f as usize - sync;
                    let v = q[p & (size - 1)] as f64;
                    if r != 0.0 { v * (1.0 - r) + q[(p - 1) & (size - 1)] as f64 * r } else { v }
                };
                let mut v = read(sa);
                if sa != sb {
                    v += (read(sb) - v) * (x0 + (x1 - x0) * t);
                }
                z[i] = (v * (g0 + (g1 - g0) * t)) as f32;
            }
            self.late[c] = late;
        }
        self.at = (self.at + BLOCK) & (size - 1);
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
