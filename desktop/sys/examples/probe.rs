//! Test bench for Windows: plays tones on an output, or measures what an output is being given.
//! probe list | probe play NAME 440,550 SECONDS | probe hear NAME 440,1000 SECONDS | probe volume NAME DB
//! probe tap PID 440,1000 SECONDS CHANNELS | probe session PID simple|channels|mute VALUE
//! `tap` measures what a single program plays, `session` changes its volume as the mixer would.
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
    let d = if a[2] == "default" { e.get_default_device(Direction::Render)? } else { all.into_iter().find(|d| d.get_friendlyname().is_ok_and(|n| n.contains(&a[2]))).ok_or("no such device")? };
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
    let freqs: Vec<f64> = a[3].split(',').map(|f| f.parse().unwrap_or(0.0)).collect();
    let secs: f64 = a[4].parse()?;
    let mut c = d.get_iaudioclient()?;
    let own = c.get_mixformat()?;
    let rate = own.get_samplespersec() as usize;
    let tau = 2.0 * std::f64::consts::PI;
    let end = std::time::Instant::now() + std::time::Duration::from_secs_f64(secs);
    if a[1] == "play" {
        let n = freqs.len();
        let f = WaveFormat::new(32, 32, SampleType::Float, rate, n, None);
        c.initialize_client(&f, Direction::Render, StreamMode::PollingShared { autoconvert: true, buffer_duration_hns: 2_000_000 }, None)?;
        let r = c.get_audiorenderclient()?;
        c.start_stream()?;
        let mut t = 0u64;
        while std::time::Instant::now() < end {
            let k = c.get_available_space_in_frames()?;
            let mut b = Vec::new();
            for i in 0..k as u64 {
                for f in &freqs {
                    b.extend_from_slice(&((0.2 * (tau * f * (t + i) as f64 / rate as f64).sin()) as f32).to_le_bytes());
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
    let x = &x[x.len() / n / 2 * n..];
    println!("{} frames", x.len() / n);
    for ch in 0..n {
        let l: Vec<String> = freqs
            .iter()
            .map(|f| {
                let (mut p, mut s) = (0.0, 0.0);
                for (i, v) in x.iter().skip(ch).step_by(n).enumerate() {
                    let w = tau * f * i as f64 / rate as f64;
                    p += *v as f64 * w.sin();
                    s += *v as f64 * w.cos();
                }
                // 0 dB: as loud as `probe play` makes it.
                format!("{:.1}", 20.0 * (2.0 * p.hypot(s) / (x.len() / n).max(1) as f64 / 0.2 + 1e-9).log10())
            })
            .collect();
        println!("{ch}: {}", l.join(" "));
    }
    Ok(())
}
#[cfg(not(windows))]
fn main() {}
