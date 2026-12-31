use std::f64::consts::PI;
use sweetspot_core::dsp::BLOCK;
use sweetspot_core::layout::*;
use sweetspot_core::params::{Params, Profile, UpMode};
use sweetspot_core::rack::*;
use sweetspot_core::resample::Follower;

const RATE: f64 = 48000.0;
fn params(profile: Profile) -> Params {
    Params { profile, ..Default::default() }
}
fn rms(x: &[f32], n: usize, c: usize) -> f64 {
    let v: Vec<f64> = x.chunks_exact(n).map(|f| f[c] as f64).collect();
    let v = &v[v.len() / 2..];
    (v.iter().map(|x| x * x).sum::<f64>() / v.len() as f64).sqrt()
}
/// Plays `secs` of tones on the given input positions (0.2 peak) through a rack.
fn play(rack: &mut Rack, n_in: usize, on: &[usize], n_out: usize, secs: f64) -> Vec<f32> {
    let pos = standard(n_in);
    let mut all = Vec::new();
    let mut out = vec![0.0; BLOCK * n_out];
    for b in 0..(secs * RATE) as usize / BLOCK {
        let mut x = vec![0.0f32; BLOCK * n_in];
        for (k, f) in x.chunks_exact_mut(n_in).enumerate() {
            for (i, v) in f.iter_mut().enumerate() {
                if on.contains(&pos[i].unwrap()) {
                    *v = (0.2 * (2.0 * PI * (300.0 + 70.0 * i as f64) * (b * BLOCK + k) as f64 / RATE).sin()) as f32;
                }
            }
        }
        rack.process(&x, &mut out);
        all.extend_from_slice(&out);
    }
    all
}

#[test]
fn an_eight_channel_stream_is_recognised_for_what_it_carries() {
    let mut r = Rack::new(RATE, &params(Profile::S51), false, &standard(8), &standard(6));
    play(&mut r, 8, &[FL, FR], 6, 0.5);
    assert_eq!(r.status().src_n, 2);
    play(&mut r, 8, &[FL, FR, FC, LFE, BL, BR], 6, 0.1);
    assert_eq!(r.status().src_n, 6, "5.1 that calls its surrounds back");
    play(&mut r, 8, &[], 6, 30.0);
    assert_eq!(r.status().src_n, 6, "silence says nothing");
    play(&mut r, 8, &[FL, FR], 6, 0.4);
    assert_eq!(r.status().src_n, 2, "after a pause the answer is quick");
    play(&mut r, 8, &[FL, FR, FC, LFE, SL, SR], 6, 5.0);
    play(&mut r, 8, &[FL, FR], 6, 0.8);
    assert_eq!(r.status().src_n, 6, "a film may rest its other channels for a moment");
    play(&mut r, 8, &[FL, FR], 6, 0.4);
    assert_eq!(r.status().src_n, 2);
    play(&mut r, 8, &[SL, SR, BL, BR], 6, 0.1);
    assert_eq!(r.status().src_n, 8);
}

/// From one source to the next, whatever they are, on every output: how long until the new one is heard
/// for what it is, and whether the sound ever drops on the way.
#[test]
fn any_change_of_source_is_quick_and_smooth() {
    let sources: [&[usize]; 6] = [&[FL, FR], &[FL, FR, FC, LFE, SL, SR], &[FL, FR, FC, LFE, BL, BR, SL, SR], &[FL, FR, FC, LFE, SL, SR, TFL, TFR, TBL, TBR], &[FL, FR, FC, LFE, BL, BR, SL, SR, TFL, TFR, TBL, TBR], &[FL, FR, FC, LFE, BL, BR]];
    let kinds = [2, 6, 8, 10, 12, 6];
    let t = BLOCK as f64 / RATE;
    for (profile, n_out) in [(Profile::Stereo, 2), (Profile::S51, 6), (Profile::S71, 8), (Profile::S714, 12), (Profile::Headphones, 2)] {
        for (i, a) in sources.iter().enumerate() {
            for (j, b) in sources.iter().enumerate().filter(|(j, _)| *j != i) {
                for pause in [0.0, 0.3] {
                    let mut r = Rack::new(RATE, &params(profile), false, &standard(12), &standard(n_out));
                    play(&mut r, 12, a, n_out, 1.5);
                    assert_eq!(r.status().src_n, kinds[i]);
                    play(&mut r, 12, &[], n_out, pause);
                    let mut wait = 0.0;
                    while r.status().src_n != kinds[j] {
                        let y = play(&mut r, 12, b, n_out, t);
                        wait += t;
                        assert!(pause > 0.0 || y.iter().any(|v| v.abs() > 1e-3), "{profile:?} {i} to {j}: silence");
                        assert!(wait < 4.0, "{profile:?} {i} to {j}, pause {pause}: too long");
                    }
                    let limit = if kinds[j] == 2 { [1.05, 0.35][(pause > 0.0) as usize] } else if pause > 0.0 { 1.05 } else { 3.05 };
                    assert!(wait <= limit, "{profile:?} {i} to {j}, pause {pause}: {wait} s");
                }
            }
        }
    }
}

#[test]
fn surrounds_find_their_speakers_whatever_the_device_calls_them() {
    let back: Positions = [FL, FR, FC, LFE, BL, BR].map(Some).to_vec();
    for out in [standard(6), back] {
        let mut r = Rack::new(RATE, &params(Profile::S51), false, &standard(8), &out);
        let y = play(&mut r, 8, &[SL], 6, 0.5);
        assert!(rms(&y, 6, 4) > 0.1 && rms(&y, 6, 5) < 1e-6);
    }
    // 5.1 on a 7.1 device uses the side speakers and leaves the backs silent.
    let mut r = Rack::new(RATE, &params(Profile::S51), false, &standard(8), &standard(8));
    let y = play(&mut r, 8, &[SL], 8, 0.5);
    assert!(rms(&y, 8, 6) > 0.1 && rms(&y, 8, 4) < 1e-6);
}

#[test]
fn heights_play_on_ten_and_twelve_channels() {
    for (p, n) in [(Profile::S514, 10), (Profile::S714, 12)] {
        let mut par = params(p);
        par.up_height = 1.0;
        par.up_mode = UpMode::Surround;
        let mut r = Rack::new(RATE, &par, false, &standard(8), &standard(n));
        let y = play(&mut r, 8, &[FL, FR], n, 0.5);
        assert!((n - 4..n).all(|c| rms(&y, n, c) > 0.005), "{n}");
        assert!(!r.status().route.short);
    }
}

#[test]
fn headphones_place_each_speaker_on_its_side() {
    let get = |c: usize| {
        let mut p = params(Profile::Headphones);
        p.up_mode = UpMode::Off;
        let mut r = Rack::new(RATE, &p, false, &standard(8), &standard(2));
        let y = play(&mut r, 8, &[c], 2, 0.5);
        20.0 * (rms(&y, 2, 0) / rms(&y, 2, 1)).log10()
    };
    for c in [FL, SL, BL] {
        assert!(get(c) > 2.0, "{}: {}", SPEAKERS[c], get(c));
        assert!(get(c + 1) < -2.0);
    }
    assert!(get(FC).abs() < 0.5);
}

#[test]
fn headphones_are_as_loud_as_plain_stereo() {
    use sweetspot_core::binaural::{Binaural, Noise};
    use sweetspot_core::dsp::{lufs, Loudness};
    for rate in [44100.0, 48000.0] {
        let mut b = Binaural::new(rate, 12);
        let (mut la, mut lb) = (Loudness::new(rate, &[FL, FR]), Loudness::new(rate, &[FL, FR]));
        let mut noise = [Noise::new(11), Noise::new(5)];
        let (mut x, mut y) = (0.0, 0.0);
        for _ in 0..1500 {
            let mut i = vec![[0.0; BLOCK]; 12];
            noise[0].fill(&mut i[0], false);
            noise[1].fill(&mut i[1], false);
            let mut o = [[0.0; BLOCK]; 2];
            b.process(&i, &mut o);
            x += la.block(i[..2].iter().map(|c| &c[..]));
            y += lb.block(o.iter().map(|c| &c[..]));
        }
        assert!((lufs(x) - lufs(y)).abs() < 0.5, "{rate}: {}", lufs(y) - lufs(x));
    }
}

#[test]
fn host_takes_any_block_size_without_gaps() {
    let (_remote, mut h) = host(RATE, params(Profile::Stereo), false, standard(2), standard(2));
    let sizes = [441, 1024, 7, 480, 129, 64];
    let (mut t, mut out) = (0usize, Vec::new());
    for i in 0..3000 {
        let n = sizes[i % sizes.len()];
        let x: Vec<f32> = (0..n).flat_map(|k| [((t + k) as f64 * 0.05).sin() as f32 * 0.5; 2]).collect();
        t += n;
        h.push(&x);
        let mut y = vec![0.0; n * 2];
        h.pull(&mut y);
        out.extend(y.chunks_exact(2).map(|f| f[0]));
    }
    // After the first moments the sine must be unbroken: its second difference is bounded.
    let bad = out[2000..].windows(3).filter(|w| (w[0] - 2.0 * w[1] + w[2]).abs() > 0.5 * 0.05 * 0.05 * 1.1).count();
    assert_eq!(bad, 0);
}

#[test]
fn changing_layout_while_playing_does_not_click() {
    let (mut remote, mut h) = host(RATE, params(Profile::Stereo), false, standard(8), standard(8));
    let mut out = Vec::new();
    for b in 0..1200 {
        if b == 400 {
            remote.set(params(Profile::S71));
        }
        if b == 800 {
            remote.set(params(Profile::Headphones));
        }
        let x: Vec<f32> = (0..BLOCK)
            .flat_map(|k| {
                let v = (0.3 * (2.0 * PI * 200.0 * (b * BLOCK + k) as f64 / RATE).sin()) as f32;
                [v, v, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
            })
            .collect();
        h.push(&x);
        let mut y = vec![0.0; BLOCK * 8];
        assert!(h.pull(&mut y));
        out.extend(y.chunks_exact(8).map(|f| f[0]));
    }
    let jump = out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    let at = out.windows(2).position(|w| (w[1] - w[0]).abs() == jump).unwrap();
    assert!(jump < 0.03, "{jump} in block {} {:?}", at / BLOCK, &out[at - 3..at + 4]);
    assert_eq!(remote.status().unwrap().route.bus, 12);
}

#[test]
fn test_tones_reach_only_their_speaker() {
    let (mut remote, mut h) = host(RATE, params(Profile::S51), false, standard(8), standard(6));
    remote.tone(Some(Tone::Speaker(SR)));
    let mut out = Vec::new();
    for _ in 0..400 {
        h.push(&[0.0; BLOCK * 8]);
        let mut y = vec![0.0; BLOCK * 6];
        h.pull(&mut y);
        out.extend(y);
    }
    assert!(rms(&out, 6, 5) > 0.02);
    assert!((0..5).all(|c| rms(&out, 6, c) == 0.0));
}

#[test]
fn follower_absorbs_clock_drift_and_rate_changes() {
    for (ri, ro, ppm) in [(48000.0, 48000.0, 300.0), (44100.0, 48000.0, -200.0), (48000.0, 44100.0, 0.0)] {
        let (mut tx, rx) = rtrb::RingBuffer::new(1 << 16);
        let mut f = Follower::new(rx, 2, ri, ro, 1200);
        let (mut t, mut owed, mut out) = (0u64, 0.0, Vec::new());
        let mut buf = vec![0.0; 960];
        for _ in 0..12000 {
            owed += 480.0 * ri / ro * (1.0 + ppm * 1e-6);
            while owed >= 1.0 {
                owed -= 1.0;
                let v = (0.5 * (2.0 * PI * 997.0 * t as f64 / ri).sin()) as f32;
                t += 1;
                assert!(tx.push(v).is_ok() && tx.push(-v).is_ok(), "reserve overflowed");
            }
            f.read(&mut buf);
            out.extend(buf.chunks_exact(2).map(|x| x[0] as f64));
        }
        assert!((f.trim() - ppm * 1e-6).abs() < 1e-4, "{}", f.trim());
        // Best-fit sine over the last stretch: whatever is left is noise and distortion.
        let y = &out[out.len() - 24000..];
        let w = 2.0 * PI * 997.0 * (1.0 + ppm * 1e-6) / ro;
        let mut best = 0.0f64;
        for j in -40..=40 {
            let w = w * (1.0 + j as f64 * 1e-6);
            let (mut a, mut b) = (0.0, 0.0);
            for (k, v) in y.iter().enumerate() {
                a += v * (w * k as f64).sin();
                b += v * (w * k as f64).cos();
            }
            let (a, b) = (a * 2.0 / y.len() as f64, b * 2.0 / y.len() as f64);
            let e: f64 = y.iter().enumerate().map(|(k, v)| (v - a * (w * k as f64).sin() - b * (w * k as f64).cos()).powi(2)).sum::<f64>() / y.len() as f64;
            best = best.max(-10.0 * (e / 0.125).log10());
        }
        assert!(best > 60.0, "{ri} to {ro}: {best} dB");
    }
}

#[test]
fn the_reserve_stays_as_short_as_deliveries_allow() {
    // Ten minutes at 300 ppm, which would pile up 180 ms if nobody followed; packets of 10 ms that come up to `late` ms after they should.
    for (late, most) in [(0.5, 4.0), (6.0, 14.0)] {
        let (mut tx, rx) = rtrb::RingBuffer::new(48000);
        let mut f = Follower::new(rx, 1, RATE, RATE, 960);
        let (mut sent, mut seed, mut buf, mut worst, mut gaps) = (0u64, 7u64, vec![0.0; 480], 0.0f64, 0);
        for i in 0..60_000u64 {
            seed = seed * 16807 % 2147483647;
            let slip = seed as f64 / 2147483647.0 * late * 48.0;
            let due = ((i as f64 * 480.0 * 1.0003 - slip) / 480.0).floor().max(0.0) as u64 + 1;
            while sent < due {
                sent += 1;
                (0..480).for_each(|_| tx.push(0.5).expect("reserve overflowed"));
            }
            f.read(&mut buf);
            if i > 6000 {
                gaps += (buf[479] < 0.4) as u32;
                worst = worst.max((f.waiting() - 24.0) / 48.0);
            }
        }
        assert!(worst < most + 10.0 && gaps < 4, "{late}: {worst} ms, {gaps} gaps");
    }
}
#[test]
fn packets_longer_than_readings_leave_no_holes() {
    for start in 0..12 {
        let (mut tx, rx) = rtrb::RingBuffer::new(48000);
        let (mut f, mut buf, mut worst) = (Follower::new(rx, 1, RATE, RATE, 960), vec![0.0; 128], 0.0f64);
        for i in start..20_000 {
            // 480 frames every 480, read by 128
            if (i * 128) / 480 != ((i + 1) * 128) / 480 {
                (0..480).for_each(|_| tx.push(0.5).expect("reserve overflowed"));
            }
            f.read(&mut buf);
            if i > 1000 {
                worst = worst.max((f.waiting() - 24.0) / 48.0);
            }
        }
        assert!(f.gaps == 0 && worst < 13.0, "{start}: {} gaps, {worst} ms", f.gaps);
    }
}
