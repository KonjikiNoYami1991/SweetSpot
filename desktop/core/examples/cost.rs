//! How much of real time each source and output costs.
use sweetspot_core::{dsp::BLOCK, params::*, rack::*};
fn main() {
    for (p, out) in [(Profile::Stereo, 2), (Profile::S714, 12), (Profile::Headphones, 2)] {
        for n in [2, 6, 8, 12] {
            let mut r = Rack::new(48000.0, &Params { profile: p, ..Default::default() }, false, &standard(n), &standard(out));
            let x: Vec<f32> = (0..BLOCK * n).map(|i| ((i * 7919) % 1000) as f32 / 5000.0).collect();
            let (mut y, t) = (vec![0.0; BLOCK * out], std::time::Instant::now());
            (0..3750).for_each(|_| r.process(&x, &mut y));
            println!("{n} to {out} {p:?}: {:.1} %", t.elapsed().as_secs_f64() * 10.0);
        }
    }
}
