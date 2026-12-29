//! The app must sound exactly like the extension: same settings, same input, same samples.
use serde::Deserialize;
use sweetspot_core::dsp::*;
use sweetspot_core::params::Params;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    rate: f64,
    max: usize,
    in_n: usize,
    params: Params,
    device: usize,
    name: String,
    speakers: usize,
    kind: String,
    short: bool,
    input: String,
    output: String,
}
fn floats(hex: &str) -> Vec<[f32; BLOCK]> {
    let b: Vec<u8> = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect();
    let v: Vec<f32> = b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
    v.chunks_exact(BLOCK).map(|c| c.try_into().unwrap()).collect()
}

#[test]
fn same_samples_as_the_extension() {
    let js = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/dump.js");
    let out = std::process::Command::new("node").arg(js).output().expect("this test needs Node.js");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let cases: Vec<Case> = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(cases.len(), 160);
    let mut worst = 0.0f32;
    for (i, c) in cases.iter().enumerate() {
        let r = c.params.profile.route(c.max);
        assert_eq!((r.device, r.name, r.speakers.len(), r.short), (c.device, &c.name[..], c.speakers, c.short), "case {i}");
        let mut e = MixEngine::new(c.rate, &c.params, r.bus, r.device, r.speakers);
        let mut o = OutStage::new(c.rate, r.device, &c.params, false);
        let (input, want) = (floats(&c.input), floats(&c.output));
        let mk = || vec![[0.0f32; BLOCK]; r.device];
        let (mut wet, mut dry, mut out) = (mk(), mk(), mk());
        for (b, (x, y)) in input.chunks_exact(c.in_n).zip(want.chunks_exact(r.device)).enumerate() {
            if b == 40 {
                o.compare(true);
            }
            e.process(x, &mut wet, &mut dry);
            o.process(&wet, &dry, &mut out);
            for (a, w) in out.iter().flatten().zip(y.iter().flatten()) {
                worst = worst.max((a - w).abs());
                assert!((a - w).abs() < 1e-5, "case {i} block {b}: {a} instead of {w} ({:?})", c.params);
            }
        }
        assert_eq!(e.kind.as_str(), c.kind, "case {i}");
    }
    println!("largest difference: {worst:e}");
}

/// The virtual speakers of the headphones: one click each, at both ears.
#[test]
fn same_virtual_speakers_as_the_extension() {
    use sweetspot_core::{binaural::Binaural, layout::SPEAKERS};
    let js = "require(process.argv[1]); const { ears, BASS } = globalThis.SweetSpot, s = process.argv[2].split(',');
        console.log(JSON.stringify([44100, 48000, 96000].map((r) => s.map((n) => (n === 'LFE' ? [[BASS], [BASS]] : ears(n, r).map((x) => [...x]))))));";
    let lib = concat!(env!("CARGO_MANIFEST_DIR"), "/../../lib/hrir.js");
    let out = std::process::Command::new("node").args(["-e", js, lib, &SPEAKERS.join(",")]).output().expect("this test needs Node.js");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let want: Vec<Vec<[Vec<f32>; 2]>> = serde_json::from_slice(&out.stdout).unwrap();
    for (rate, speakers) in [44100.0, 48000.0, 96000.0].into_iter().zip(want) {
        for (c, ears) in speakers.iter().enumerate() {
            let mut b = Binaural::new(rate, 12);
            let mut got = [Vec::new(), Vec::new()];
            for k in 0..4 {
                let mut x = vec![[0.0; BLOCK]; 12];
                x[c][0] = if k == 0 { 1.0 } else { 0.0 };
                let mut y = [[0.0; BLOCK]; 2];
                b.process(&x, &mut y);
                (0..2).for_each(|e| got[e].extend(y[e]));
            }
            for (e, (g, w)) in got.iter().zip(ears).enumerate() {
                let top = w.iter().fold(0.0f32, |a, v| a.max(v.abs()));
                for (i, a) in g.iter().enumerate() {
                    let w = w.get(i).copied().unwrap_or(0.0);
                    assert!((a - w).abs() < 1e-4 * top, "{rate} Hz, {} ear {e} sample {i}: {a} instead of {w}, ratio {}", SPEAKERS[c], a / w);
                }
            }
        }
    }
}
