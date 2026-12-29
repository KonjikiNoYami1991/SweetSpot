//! Virtual speakers for headphones: 7.1.4 room rendered to two ears with measured head responses.
use crate::dsp::{Loudness, BLOCK};
use crate::hrir::*;
use crate::layout::*;
use std::f64::consts::PI;

struct Ear {
    from: usize,
    to: usize,
    taps: Vec<f32>,
}
pub struct Binaural {
    ears: Vec<Ear>,
    past: Vec<Vec<f32>>,
    len: usize,
    bass: f32,
}

/// Windowed-sinc conversion of a short response to another rate.
fn convert(x: &[f64], rate: f64) -> Vec<f64> {
    let r = rate / RATE;
    let cut = r.min(1.0);
    (0..(x.len() as f64 * r).ceil() as usize)
        .map(|i| {
            let t = i as f64 / r;
            x.iter()
                .enumerate()
                .map(|(k, v)| {
                    let d = t - k as f64;
                    let w = 24.0;
                    if d.abs() >= w {
                        return 0.0;
                    }
                    let a = PI * d * cut;
                    v * if a.abs() < 1e-9 { cut } else { a.sin() / a * cut } * (0.5 + 0.5 * (PI * d / w).cos())
                })
                .sum::<f64>()
                / r
        })
        .collect()
}

impl Binaural {
    pub fn new(rate: f64, bus: usize) -> Self {
        let room: [(usize, &[[i16; TAPS]; 2]); NB - 1] = [
            (FL, &AZ30),
            (FR, &AZ30),
            (FC, &AZ0),
            (BL, &AZ145),
            (BR, &AZ145),
            (SL, &AZ100),
            (SR, &AZ100),
            (TFL, &TOP45),
            (TFR, &TOP45),
            (TBL, &TOP135),
            (TBR, &TOP135),
        ];
        let map = layout_for(bus);
        let mut ears = Vec::new();
        for (c, pair) in room {
            let Some(from) = map.iter().position(|&x| x == c) else { continue };
            for (ear, h) in pair.iter().enumerate() {
                // The set covers the right half of the head; left speakers swap the ears.
                let to = if c != FC && c & 1 == 0 { 1 - ear } else { ear };
                let x: Vec<f64> = h.iter().map(|v| *v as f64 / 32768.0).collect();
                ears.push(Ear { from, to, taps: convert(&x, rate).into_iter().map(|v| v as f32).collect() });
            }
        }
        // Same loudness as the plain stereo programme: front speakers with pink-like noise measured K-weighted.
        let len = ears[0].taps.len();
        let mut b = Binaural { ears, past: vec![vec![0.0; len - 1 + BLOCK]; map.len()], len, bass: 0.0 };
        let gain = b.measure(rate) as f32;
        for e in &mut b.ears {
            for t in &mut e.taps {
                *t *= gain;
            }
        }
        b.bass = 0.7;
        for p in &mut b.past {
            p.fill(0.0);
        }
        b
    }
    fn measure(&mut self, rate: f64) -> f64 {
        let (mut a, mut b) = (Loudness::new(rate, &[FL, FR]), Loudness::new(rate, &[FL, FR]));
        let mut noise = [Noise::new(1), Noise::new(7)];
        let mut input = vec![[0.0f32; BLOCK]; self.past.len()];
        let mut out = [[0.0f32; BLOCK]; 2];
        let (mut x, mut y) = (0.0, 0.0);
        for k in 0..400 {
            noise[0].fill(&mut input[0], false);
            noise[1].fill(&mut input[1], false);
            self.process(&input, &mut out);
            let (p, q) = (a.block(input[..2].iter().map(|c| &c[..])), b.block(out.iter().map(|c| &c[..])));
            if k > 40 {
                x += p;
                y += q;
            }
        }
        (x / y).sqrt()
    }
    pub fn process(&mut self, input: &[[f32; BLOCK]], out: &mut [[f32; BLOCK]; 2]) {
        let keep = self.len - 1;
        for (p, x) in self.past.iter_mut().zip(input) {
            p.copy_within(BLOCK.., 0);
            p[keep..].copy_from_slice(x);
        }
        for o in out.iter_mut() {
            o.fill(0.0);
        }
        for e in &self.ears {
            let p = &self.past[e.from];
            if p.iter().all(|v| *v == 0.0) {
                continue;
            }
            for (i, t) in e.taps.iter().enumerate() {
                let x = &p[keep - i..keep - i + BLOCK];
                for (o, x) in out[e.to].iter_mut().zip(x) {
                    *o += t * x;
                }
            }
        }
        if let Some(lfe) = input.get(3) {
            for k in 0..BLOCK {
                out[0][k] += lfe[k] * self.bass;
                out[1][k] += lfe[k] * self.bass;
            }
        }
    }
}

/// Pink noise, or a low rumble for the subwoofer.
pub struct Noise {
    seed: u32,
    p: [f64; 3],
}
impl Noise {
    pub fn new(seed: u32) -> Self {
        Noise { seed, p: [0.0; 3] }
    }
    pub fn fill(&mut self, out: &mut [f32; BLOCK], low: bool) {
        for o in out {
            self.seed = ((self.seed as u64 * 48271) % 0x7fff_ffff) as u32;
            let w = self.seed as f64 / 0x4000_0000 as f64 - 1.0;
            let p = &mut self.p;
            *o = if low {
                p[0] += 0.0104 * (w - p[0]);
                p[1] += 0.0104 * (p[0] - p[1]);
                p[1] * 6.0
            } else {
                p[0] = 0.99765 * p[0] + w * 0.099046;
                p[1] = 0.963 * p[1] + w * 0.2965164;
                p[2] = 0.57 * p[2] + w * 1.0526913;
                (p[0] + p[1] + p[2] + w * 0.1848) * 0.05
            } as f32;
        }
    }
}
