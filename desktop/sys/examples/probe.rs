#![allow(non_snake_case)] // the system's own names
//! Test bench for Windows: plays tones on an output, or measures what an output is being given.
//! probe list | probe play NAME 440,550 SECONDS | probe hear NAME 440,1000 SECONDS | probe volume NAME DB
//! probe tap PID 440,1000 SECONDS CHANNELS | probe session PID simple|channels|mute VALUE
//! `tap` measures what a single program plays, `session` changes its volume as the mixer would.
//! probe take NAME 440,550 SECONDS: plays like `play`, but keeps the device for itself (exclusive mode).
//! probe record NAME 440,550 SECONDS: like `hear`, from an input: the far end of a cable.
//! probe delay NAME CLICKS WHO: has WHO, a copy of itself, play clicks, and listens to the same output. Sweet Spot turns the original down,
//! not off, so both can be found in one recording: the original, and what we made of it.
//! probe taplag NAME CLICKS WHO: how late Windows hands over the sound of a single program, for some sizes of buffer.
//! probe exclusive NAME: may programs take this device for themselves?
//! probe layout NAME CHANNELS | probe default NAME: as in the sound settings.
//! `play` takes two more: seconds to fade in, and a tone that a copy of itself, started 5 s later, plays the same way.
//! NAME is part of a device name, or "default". One frequency per channel when playing, 0 is silence.
#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use wasapi::*;
    let _ = windows_core::init_mta()?;
    let a: Vec<String> = std::env::args().collect();
    let e = DeviceEnumerator::new()?;
    let all: Vec<Device> = e.get_device_collection(Direction::Render)?.into_iter().flatten().collect();
    if a.get(1).is_none_or(|c| c == "list") {
        for d in all {
            let f = d.get_iaudioclient()?.get_mixformat()?;
            println!("{} | {} Hz, {} channels, mask {:x}", d.get_friendlyname()?, f.get_samplespersec(), f.get_nchannels(), f.get_dwchannelmask());
        }
        return Ok(());
    }
    if a[1] == "session" {
        use windows::Win32::Media::Audio::*;
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
        use windows_core::Interface;
        let (pid, v): (u32, f32) = (a[2].parse()?, a[4].parse()?);
        // SAFETY: plain COM calls on interfaces we hold.
        unsafe {
            let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let all = e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            for i in 0..all.GetCount()? {
                let m: IAudioSessionManager2 = all.Item(i)?.Activate(CLSCTX_ALL, None)?;
                let list = m.GetSessionEnumerator()?;
                for j in 0..list.GetCount()? {
                    let s = list.GetSession(j)?;
                    if s.cast::<IAudioSessionControl2>()?.GetProcessId().unwrap_or(0) != pid {
                        continue;
                    }
                    let (one, many) = (s.cast::<ISimpleAudioVolume>()?, s.cast::<IChannelAudioVolume>()?);
                    match a[3].as_str() {
                        "simple" => one.SetMasterVolume(v, std::ptr::null())?,
                        "mute" => one.SetMute(v != 0.0, std::ptr::null())?,
                        _ => {
                            let x = vec![v; many.GetChannelCount()? as usize];
                            many.SetAllVolumes(&x, std::ptr::null())?
                        }
                    }
                    println!("session {pid}: volume {}, mute {:?}, channels {}", one.GetMasterVolume()?, one.GetMute()?, many.GetChannelCount()?);
                }
            }
        }
        return Ok(());
    }
    if a[1] == "tap" {
        let n: usize = a[5].parse()?;
        let mut c = AudioClient::new_application_loopback_client(a[2].parse()?, true).join()?;
        let f = WaveFormat::new(32, 32, SampleType::Float, 48000, n, None);
        c.initialize_client(&f, Direction::Capture, StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 200_000 }, None)?;
        return listen(c, &a, n, 48000);
    }
    let all = if a[1] == "record" { e.get_device_collection(Direction::Capture)?.into_iter().flatten().collect() } else { all };
    let d = if a[2] == "default" { e.get_default_device(Direction::Render)? } else { all.into_iter().find(|d| d.get_friendlyname().is_ok_and(|n| n.contains(&a[2]))).ok_or("no such device")? };
    if a[1] == "layout" || a[1] == "default" {
        let id = windows_core::HSTRING::from(d.get_id()?);
        let id = windows_core::PCWSTR(id.as_ptr());
        // SAFETY: the shape of this interface has not changed since Windows 7.
        unsafe {
            let p: IPolicyConfig = windows::Win32::System::Com::CoCreateInstance(&windows_core::GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9), None, windows::Win32::System::Com::CLSCTX_ALL)?;
            if a[1] == "default" {
                (0..3).try_for_each(|r| p.SetDefaultEndpoint(id, r).ok())?;
            } else {
                let n: usize = a[3].parse()?;
                // WAVEFORMATEXTENSIBLE, byte by byte.
                let format = |bits: usize, tag: u8| {
                    let mut b = Vec::new();
                    let mut w = |v: usize, len: usize| b.extend_from_slice(&v.to_le_bytes()[..len]);
                    let align = n * bits / 8;
                    [(0xfffe, 2), (n, 2), (48000, 4), (48000 * align, 4), (align, 2), (bits, 2), (22, 2), (bits, 2), (if n == 2 { 3 } else { 0x3f }, 4)].into_iter().for_each(|(v, l)| w(v, l));
                    b.extend_from_slice(&[tag, 0, 0, 0, 0, 0, 0x10, 0, 0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71]);
                    b
                };
                p.SetDeviceFormat(id, format(16, 1).as_ptr().cast(), format(32, 3).as_ptr().cast()).ok()?;
            }
        }
        return Ok(());
    }
    if a[1] == "volume" {
        use windows::Win32::Media::Audio::{Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator};
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
        let id = windows_core::HSTRING::from(d.get_id()?);
        // SAFETY: plain COM calls; the string outlives them.
        unsafe {
            let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let v: IAudioEndpointVolume = e.GetDevice(windows_core::PCWSTR(id.as_ptr()))?.Activate(CLSCTX_ALL, None)?;
            v.SetMasterVolumeLevel(a[3].parse()?, std::ptr::null())?;
            println!("volume of {}: {} dB", d.get_friendlyname()?, v.GetMasterVolumeLevel()?);
        }
        return Ok(());
    }
    if a[1] == "exclusive" {
        let id = windows_core::HSTRING::from(d.get_id()?);
        let key = windows::Win32::Foundation::PROPERTYKEY { fmtid: windows_core::GUID::from_u128(0xb3f8fa53_0004_438e_9003_51a46e139bfc), pid: 3 };
        let mut v = windows::Win32::System::Com::StructuredStorage::PROPVARIANT::default();
        // SAFETY: as for `layout`.
        unsafe {
            let p: IPolicyConfig = windows::Win32::System::Com::CoCreateInstance(&windows_core::GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9), None, windows::Win32::System::Com::CLSCTX_ALL)?;
            if let Some(yes) = a.get(3) {
                let v = windows::Win32::System::Com::StructuredStorage::PROPVARIANT::from(yes.parse::<u32>()?);
                println!("set: {:?}", p.SetPropertyValue(windows_core::PCWSTR(id.as_ptr()), 0, &key, &v));
            }
            p.GetPropertyValue(windows_core::PCWSTR(id.as_ptr()), 0, &key, &mut v).ok()?;
        }
        // SAFETY: the type is always there. Never touched, the value is empty, and that means yes.
        let vt = unsafe { v.Anonymous.Anonymous.vt };
        eprintln!("type {vt:?}, value {:?}", u32::try_from(&v));
        println!("{}", if vt.0 == 0 || u32::try_from(&v).unwrap_or(1) != 0 { "allowed" } else { "refused" });
        return Ok(());
    }
    if a[1] == "delay" {
        return delay(d, &a[4], a[3].parse()?);
    }
    if a[1] == "taplag" {
        return taplag(d, &a[4], a[3].parse()?);
    }
    if a[1] == "click" {
        return click(d, a[3].parse()?);
    }
    let freqs: Vec<f64> = a[3].split(',').map(|f| f.parse().unwrap_or(0.0)).collect();
    let secs: f64 = a[4].parse()?;
    let mut c = d.get_iaudioclient()?;
    let own = c.get_mixformat()?;
    let rate = own.get_samplespersec() as usize;
    let tau = 2.0 * std::f64::consts::PI;
    let end = std::time::Instant::now() + std::time::Duration::from_secs_f64(secs);
    if a[1] == "take" {
        // Sixteen bits: what every device takes.
        let n = freqs.len();
        let f = c.is_supported_exclusive_with_quirks(&WaveFormat::new(16, 16, SampleType::Int, rate, n, None))?;
        let (period, _) = c.get_device_period()?;
        c.initialize_client(&f, Direction::Render, StreamMode::PollingExclusive { period_hns: period, buffer_duration_hns: period * 10 }, None)?;
        let r = c.get_audiorenderclient()?;
        c.start_stream()?;
        println!("taken");
        let mut t = 0u64;
        while std::time::Instant::now() < end {
            let k = c.get_available_space_in_frames()?;
            let mut b = Vec::new();
            for i in t..t + k as u64 {
                for f in &freqs {
                    b.extend_from_slice(&((0.2 * 32767.0 * (tau * f * i as f64 / rate as f64).sin()) as i16).to_le_bytes());
                }
            }
            t += k as u64;
            r.write_to_device(&b, None)?;
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    } else if a[1] == "play" {
        let n = freqs.len();
        let f = WaveFormat::new(32, 32, SampleType::Float, rate, n, None);
        c.initialize_client(&f, Direction::Render, StreamMode::PollingShared { autoconvert: true, buffer_duration_hns: 2_000_000 }, None)?;
        let r = c.get_audiorenderclient()?;
        c.start_stream()?;
        let fade: f64 = a.get(5).map_or(Ok(0.0), |f| f.parse())?;
        let born = std::time::Instant::now();
        let mut child = a.get(6);
        let mut t = 0u64;
        while std::time::Instant::now() < end {
            if let Some(f) = child.filter(|_| born.elapsed().as_secs() >= 5) {
                std::process::Command::new(std::env::current_exe()?).args(["play", &a[2], f, "20", &a[5]]).spawn()?;
                child = None;
            }
            let k = c.get_available_space_in_frames()?;
            let mut b = Vec::new();
            for i in 0..k as u64 {
                for f in &freqs {
                    b.extend_from_slice(&((0.2 * if fade > 0.0 { ((t + i) as f64 / rate as f64 / fade).min(1.0) } else { 1.0 } * (tau * f * (t + i) as f64 / rate as f64).sin()) as f32).to_le_bytes());
                }
            }
            t += k as u64;
            r.write_to_device(&b, None)?;
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    } else {
        let n = own.get_nchannels() as usize;
        let f = WaveFormat::new(32, 32, SampleType::Float, rate, n, Some(own.get_dwchannelmask()));
        c.initialize_client(&f, Direction::Capture, StreamMode::PollingShared { autoconvert: true, buffer_duration_hns: 5_000_000 }, None)?;
        return listen(c, &a, n, rate);
    }
    Ok(())
}
#[cfg(windows)]
#[windows_core::interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: windows_core::IUnknown {
    fn u1(&self) -> windows_core::HRESULT;
    fn u2(&self) -> windows_core::HRESULT;
    fn u3(&self) -> windows_core::HRESULT;
    fn SetDeviceFormat(&self, id: windows_core::PCWSTR, device: *const windows::Win32::Media::Audio::WAVEFORMATEX, mix: *const windows::Win32::Media::Audio::WAVEFORMATEX) -> windows_core::HRESULT;
    fn u5(&self) -> windows_core::HRESULT;
    fn u6(&self) -> windows_core::HRESULT;
    fn u7(&self) -> windows_core::HRESULT;
    fn u8(&self) -> windows_core::HRESULT;
    fn GetPropertyValue(&self, id: windows_core::PCWSTR, effects: i32, key: *const windows::Win32::Foundation::PROPERTYKEY, value: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::HRESULT;
    fn SetPropertyValue(&self, id: windows_core::PCWSTR, effects: i32, key: *const windows::Win32::Foundation::PROPERTYKEY, value: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::HRESULT;
    fn SetDefaultEndpoint(&self, id: windows_core::PCWSTR, role: i32) -> windows_core::HRESULT;
}
/// The computer's clock, which also stamps sound, in milliseconds.
#[cfg(windows)]
fn now() -> f64 {
    let (mut t, mut f) = (0i64, 0i64);
    // SAFETY: two numbers of ours.
    unsafe {
        let _ = windows::Win32::System::Performance::QueryPerformanceCounter(&mut t);
        let _ = windows::Win32::System::Performance::QueryPerformanceFrequency(&mut f);
    }
    t as f64 / f as f64 * 1000.0
}
#[cfg(windows)]
fn taplag(d: wasapi::Device, who: &str, clicks: usize) -> Result<(), Box<dyn std::error::Error>> {
    use wasapi::*;
    let own = d.get_iaudioclient()?.get_mixformat()?;
    let (rate, n) = (own.get_samplespersec() as usize, own.get_nchannels() as usize);
    let f = WaveFormat::new(32, 32, SampleType::Float, rate, n, Some(own.get_dwchannelmask()));
    let (def, min) = d.get_iaudioclient()?.get_device_period()?;
    println!("period {} ms, shortest {} ms", def as f64 / 1e4, min as f64 / 1e4);
    println!("shared periods, in frames: {:?}", d.get_iaudioclient()?.get_shared_mode_engine_period(&own));
    for hns in [0i64, 200_000] {
        let mut other = std::process::Command::new(std::env::current_exe()?.with_file_name(who)).args(["click", "default", &clicks.to_string()]).stdout(std::process::Stdio::piped()).spawn()?;
        let mut hear = d.get_iaudioclient()?;
        hear.initialize_client(&f, Direction::Capture, StreamMode::PollingShared { autoconvert: true, buffer_duration_hns: 5_000_000 }, None)?;
        let mut tap = AudioClient::new_application_loopback_client(other.id(), true).join()?;
        if let Err(e) = tap.initialize_client(&f, Direction::Capture, StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: hns }, None) {
            println!("buffer {} ms: {e}", hns as f64 / 1e4);
            other.wait()?;
            continue;
        }
        let event = tap.set_get_eventhandle()?;
        let (c, t) = (hear.get_audiocaptureclient()?, tap.get_audiocaptureclient()?);
        hear.start_stream()?;
        tap.start_stream()?;
        let mut buf = vec![0u8; rate * n * 4];
        // Start of each click: in the mix; by the stamp on the packet; when the packet came.
        let (mut mix, mut stamped, mut came) = (Vec::<f64>::new(), Vec::<f64>::new(), Vec::<f64>::new());
        let mut sizes = std::collections::BTreeMap::new();
        while other.try_wait()?.is_none() {
            let _ = event.wait_for_event(20);
            for (k, c) in [(0, &t), (1, &c)] {
                while c.get_next_packet_size()?.unwrap_or(0) > 0 {
                    let (frames, info) = c.read_from_device(&mut buf)?;
                    let at = now();
                    if k == 0 {
                        *sizes.entry(frames).or_insert(0) += 1;
                    }
                    let first = buf[..frames as usize * n * 4].chunks_exact(n * 4).position(|x| !info.flags.silent && f32::from_le_bytes([x[0], x[1], x[2], x[3]]).abs() > 0.1);
                    if let Some(i) = first {
                        let when = info.timestamp as f64 / 1e4 + i as f64 * 1000.0 / rate as f64;
                        if k == 1 {
                            if mix.last().is_none_or(|m| when > m + 100.0) {
                                mix.push(when);
                            }
                        } else if came.last().is_none_or(|m| at > m + 100.0) {
                            came.push(at);
                            stamped.push(when);
                        }
                    }
                }
            }
        }
        let mid = |v: &[f64]| {
            let mut x: Vec<f64> = v.iter().filter_map(|v| mix.iter().map(|m| v - m).min_by(|a, b| a.abs().total_cmp(&b.abs()))).collect();
            x.sort_by(f64::total_cmp);
            format!("{:.1} ({:.1} to {:.1})", x.get(x.len() / 2).unwrap_or(&f64::NAN), x.first().unwrap_or(&f64::NAN), x.last().unwrap_or(&f64::NAN))
        };
        println!("buffer {} ms: stamped {} | came {} | packets {:?}", hns as f64 / 1e4, mid(&stamped), mid(&came), sizes);
    }
    Ok(())
}
/// A click every half second. Says when each was handed to Windows, on the clock that also stamps sound.
#[cfg(windows)]
fn click(d: wasapi::Device, clicks: usize) -> Result<(), Box<dyn std::error::Error>> {
    use wasapi::*;
    let mut c = d.get_iaudioclient()?;
    let rate = c.get_mixformat()?.get_samplespersec() as usize;
    c.initialize_client(&WaveFormat::new(32, 32, SampleType::Float, rate, 2, None), Direction::Render, StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 200_000 }, None)?;
    let event = c.set_get_eventhandle()?;
    let r = c.get_audiorenderclient()?;
    c.start_stream()?;
    let (mut t, mut sent) = (0, 0);
    while sent <= clicks {
        event.wait_for_event(1000)?;
        let k = c.get_available_space_in_frames()? as usize;
        let mut b = Vec::with_capacity(k * 8);
        for i in t..t + k {
            let p = i % (rate / 2);
            if p == 0 {
                println!("{}", now());
                sent += 1;
            }
            let v = if p < rate / 1000 { 0.5 * (std::f32::consts::TAU * p as f32 * 1000.0 / rate as f32).sin() } else { 0.0 };
            [v, v].iter().for_each(|v| b.extend_from_slice(&v.to_le_bytes()));
        }
        t += k;
        r.write_to_device(&b, None)?;
    }
    Ok(())
}
/// Milliseconds, in the middle of all the clicks: from handing a click to Windows to the original in the
/// mix, and from the original to ours.
#[cfg(windows)]
fn delay(d: wasapi::Device, who: &str, clicks: usize) -> Result<(), Box<dyn std::error::Error>> {
    use wasapi::*;
    let mut hear = d.get_iaudioclient()?;
    let own = hear.get_mixformat()?;
    let (rate, n) = (own.get_samplespersec() as usize, own.get_nchannels() as usize);
    let f = WaveFormat::new(32, 32, SampleType::Float, rate, n, Some(own.get_dwchannelmask()));
    hear.initialize_client(&f, Direction::Capture, StreamMode::PollingShared { autoconvert: true, buffer_duration_hns: 5_000_000 }, None)?;
    let c = hear.get_audiocaptureclient()?;
    hear.start_stream()?;
    let mut other = std::process::Command::new(std::env::current_exe()?.with_file_name(who)).args(["click", "default", &clicks.to_string()]).stdout(std::process::Stdio::piped()).spawn()?;
    let mut heard: Vec<(f64, f32)> = Vec::new(); // when, how loud
    let mut buf = vec![0u8; rate * n * 4];
    while other.try_wait()?.is_none() {
        while c.get_next_packet_size()?.unwrap_or(0) > 0 {
            let (frames, info) = c.read_from_device(&mut buf)?;
            for (i, x) in buf[..frames as usize * n * 4].chunks_exact(n * 4).enumerate() {
                let top = x.chunks_exact(4).map(|v| f32::from_le_bytes([v[0], v[1], v[2], v[3]]).abs()).fold(0.0, f32::max);
                heard.push((info.timestamp as f64 / 10000.0 + i as f64 * 1000.0 / rate as f64, if info.flags.silent { 0.0 } else { top }));
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let sent: Vec<f64> = std::io::read_to_string(other.stdout.take().ok_or("no answer")?)?.lines().filter_map(|l| l.parse().ok()).collect();
    let (mut first, mut ours, mut level) = (Vec::new(), Vec::new(), Vec::new());
    // The first clicks go by while the app notices the program.
    for s in &sent[6..clicks] {
        let x: Vec<_> = heard.iter().filter(|h| h.0 >= *s && h.0 < s + 480.0).collect();
        // Where a click starts: at a quarter of the top of what comes in the 3 ms after the first sign of it.
        let start = |least: f32| {
            let i = x.iter().position(|h| h.1 > least)?;
            let top = x[i..].iter().take(rate * 3 / 1000).fold(0.0f32, |a, h| a.max(h.1));
            x[i..].iter().find(|h| h.1 > top / 4.0).map(|h| h.0)
        };
        let top = x.iter().fold(0.0f32, |a, h| a.max(h.1));
        if let (Some(a), Some(b)) = (start(2e-5), start(top / 4.0)) {
            first.push(a - s);
            ours.push(b - a);
            level.push(top as f64);
            if b - a > 0.1 && first.len() == 1 {
                // Every half millisecond, the loudest: shows what came before.
                let from = x.iter().position(|h| h.0 >= a).unwrap_or(0).saturating_sub(rate / 1000);
                let shape: Vec<String> = x[from..].chunks(rate / 2000).take(40).map(|c| format!("{:.0e}", c.iter().fold(0.0f32, |a, h| a.max(h.1)))).collect();
                println!("shape {}", shape.join(" "));
            }
        }
    }
    let mid = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        (v.get(v.len() / 2).copied().unwrap_or(f64::NAN), v.first().copied().unwrap_or(f64::NAN), v.last().copied().unwrap_or(f64::NAN))
    };
    let (a, b, l) = (mid(&mut first), mid(&mut ours), mid(&mut level));
    println!("windows {:.1} | added {:.1} | from {:.1} to {:.1} | level {:.5} | clicks {}", a.0, b.0, b.1, b.2, l.0, ours.len());
    Ok(())
}
#[cfg(windows)]
fn listen(c: wasapi::AudioClient, a: &[String], n: usize, rate: usize) -> Result<(), Box<dyn std::error::Error>> {
    let freqs: Vec<f64> = a[3].split(',').map(|f| f.parse().unwrap_or(0.0)).collect();
    let tau = 2.0 * std::f64::consts::PI;
    let end = std::time::Instant::now() + std::time::Duration::from_secs_f64(a[4].parse()?);
    let r = c.get_audiocaptureclient()?;
    c.start_stream()?;
    let mut q = std::collections::VecDeque::new();
    while std::time::Instant::now() < end {
        while r.get_next_packet_size()?.unwrap_or(0) > 0 {
            r.read_from_device_to_deque(&mut q)?;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let x: Vec<f32> = q.make_contiguous().chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
    // `watch` keeps the beginning, `hear` lets things settle.
    let x = if a[1] == "watch" { &x[..] } else { &x[x.len() / n / 2 * n..] };
    println!("{} frames, peak {:.3}", x.len() / n, x.iter().fold(0.0f32, |a, b| a.max(b.abs())));
    for ch in 0..n {
        let l: Vec<String> = freqs
            .iter()
            .map(|f| {
                // By tenths of a second: the pitch may be off by a hair while two clocks find each other.
                let (mut p, mut s, mut power, mut blocks) = (0.0, 0.0, 0.0, 0);
                for (i, v) in x.iter().skip(ch).step_by(n).enumerate() {
                    let w = tau * f * i as f64 / rate as f64;
                    p += *v as f64 * w.sin();
                    s += *v as f64 * w.cos();
                    if (i + 1) % (rate / 10) == 0 {
                        power += p * p + s * s;
                        blocks += 1;
                        (p, s) = (0.0, 0.0);
                    }
                }
                // 0 dB: as loud as `probe play` makes it.
                let level = 2.0 * (power / blocks.max(1) as f64).sqrt() / (rate / 10) as f64;
                format!("{:.1}", 20.0 * (level / 0.2 + 1e-9).log10())
            })
            .collect();
        println!("{ch}: {}", l.join(" "));
    }
    Ok(())
}
#[cfg(not(windows))]
fn main() {}
