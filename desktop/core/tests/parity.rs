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
