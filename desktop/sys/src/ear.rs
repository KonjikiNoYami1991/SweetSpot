//! How late our own sound really is. Windows says when it plays what we write, but not every device counts
//! the same way, and nobody says how long the sound of a program is held before it reaches us. So for a
//! moment we pick up ourselves, exactly as we pick up the programs: whatever Windows adds to one it adds
//! to the other, and the difference between the two is the delay.
use super::*;
use wasapi::AudioClient;

/// Samples to compare: a twentieth of a second, more or less.
const PIECE: usize = 2400;

/// What we wrote lately, one channel made of all.
#[derive(Default)]
pub struct Page {
    said: Vec<f32>,
    /// Frames written before the first one in `said`.
    from: u64,
    /// When the device will play frame 0, as its clock has it, in microseconds.
    zero: f64,
    done: bool,
}
#[derive(Default)]
pub struct Ear {
    page: Mutex<Page>,
    /// Microseconds between what the clock promises and what we hear. `i64::MIN` until we know.
    off: std::sync::atomic::AtomicI64,
}
impl Ear {
    pub fn new() -> Self {
        Ear { page: Mutex::default(), off: i64::MIN.into() }
    }
    /// Milliseconds to add to what the clock promises.
    pub fn off(&self) -> Option<f64> {
        Some(self.off.load(Ordering::Relaxed)).filter(|v| *v != i64::MIN).map(|v| v as f64 / 1000.0)
    }
    /// `sent`: frames written before these.
    pub fn wrote(&self, sent: u64, zero: f64, x: &[f32], n: usize, rate: u32) {
        let Ok(mut p) = self.page.try_lock() else { return };
        if p.done {
            return;
        }
        let most = rate as usize;
        if p.said.capacity() < most * 2 {
            p.said.reserve_exact(most * 2);
        }
        if p.from + p.said.len() as u64 != sent || p.said.len() + x.len() / n > most * 2 {
            let drop = if p.from + p.said.len() as u64 == sent { p.said.len().saturating_sub(most) } else { p.said.len() };
            p.said.drain(..drop);
            p.from = sent - p.said.len() as u64;
        }
        p.zero = zero;
        p.said.extend(x.chunks_exact(n).map(|f| f.iter().sum::<f32>()));
    }
}

fn power(v: &[f32]) -> f64 {
    v.iter().map(|a| *a as f64 * *a as f64).sum()
}
/// Where `x` is in `y`: only if it is there, and in one place.
fn find(x: &[f32], y: &[f32]) -> Option<usize> {
    let px = power(x);
    if y.len() < x.len() {
        return None;
    }
    let mut py = power(&y[..x.len()]);
    let like: Vec<f32> = (0..=y.len() - x.len())
        .map(|i| {
            if i > 0 {
                py += (y[i + x.len() - 1] as f64).powi(2) - (y[i - 1] as f64).powi(2);
            }
            let dot: f32 = x.chunks(8).zip(y[i..].chunks(8)).map(|(a, b)| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>()).sum();
            (dot as f64 / (px * py.max(1e-12)).sqrt()) as f32
        })
        .collect();
    let (at, top) = like.iter().copied().enumerate().max_by(|a, b| a.1.total_cmp(&b.1))?;
    let second = like.iter().enumerate().filter(|(i, _)| i.abs_diff(at) > 60).map(|(_, v)| *v).fold(0.0, f32::max);
    (top > 0.98 && second < 0.95).then_some(at)
}

/// Listens until it is sure, then goes away.
pub fn listen(ear: &Ear, d: &Out, stop: &AtomicBool) -> Res {
    let n = d.channels;
    let mut client = AudioClient::new_application_loopback_client(std::process::id(), true).join()?;
    let f = WaveFormat::new(32, 32, SampleType::Float, d.rate as usize, n, Some(d.mask));
    client.initialize_client(&f, Direction::Capture, StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 200_000 }, None)?;
    let event = client.set_get_eventhandle()?;
    let capture = client.get_audiocaptureclient()?;
    let align = f.get_blockalign() as usize;
    let mut buf = vec![0u8; d.rate as usize * align];
    let (mut x, mut start) = (Vec::with_capacity(PIECE * 2), 0u64);
    let (mut offs, mut tries, mut broken) = (Vec::<f64>::new(), 0, 0u32);
    let times = std::env::var_os("SWEETSPOT_TIMES").is_some();
    client.start_stream()?;
    while !stop.load(Ordering::Relaxed) {
        let _ = event.wait_for_event(100);
        let mut full = false;
        while !full && capture.get_next_packet_size()?.unwrap_or(0) > 0 {
            let (frames, info) = capture.read_from_device(&mut buf)?;
            let end = stamp(&info, frames as usize, d.rate);
            let begin = end - frames as u64 * 1_000_000 / d.rate as u64;
            // A piece in one breath: the times of its packets must follow each other.
            let due = start + x.len() as u64 * 1_000_000 / d.rate as u64;
            if due.abs_diff(begin) > 2000 {
                broken += !x.is_empty() as u32;
                x.clear();
            }
            if x.is_empty() {
                start = begin;
            }
            if info.flags.silent {
                x.resize(x.len() + frames as usize, 0.0);
            } else {
                x.extend(buf[..frames as usize * align].chunks_exact(align).map(|f| f.chunks_exact(4).map(|v| f32::from_le_bytes([v[0], v[1], v[2], v[3]])).sum::<f32>()));
            }
            full = x.len() >= PIECE;
        }
        if !full {
            continue;
        }
        // Silence says nothing.
        if power(&x) < 1e-5 * PIECE as f64 {
            x.clear();
            continue;
        }
        let (said, from, zero) = {
            let p = lock(&ear.page);
            let back = p.said.len().saturating_sub(d.rate as usize * 3 / 10);
            (p.said[back..].to_vec(), p.from + back as u64, p.zero)
        };
        let found = find(&x[..PIECE], &said);
        if times {
            eprintln!("ear: try {tries}, {found:?} in {}, {broken} broken, power {:.3}", said.len(), power(&x));
        }
        if let Some(at) = found {
            offs.push(start as f64 - (zero + (from + at as u64) as f64 * 1e6 / d.rate as f64));
            if times {
                eprintln!("ear: {offs:.0?}");
            }
            // The last ones agree: that is it.
            if offs.len() >= 5 {
                let mut last = offs[offs.len() - 5..].to_vec();
                last.sort_by(f64::total_cmp);
                if last[4] - last[0] < 2000.0 {
                    ear.off.store(last[2] as i64, Ordering::Relaxed);
                    break;
                }
            }
        }
        x.clear();
        // Not for ever at the same pace: some sounds look like themselves everywhere.
        tries += 1;
        for _ in 0..if tries < 20 { 3 } else { 50 } {
            if !stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        // What came in meanwhile is old.
        while capture.get_next_packet_size()?.unwrap_or(0) > 0 {
            capture.read_from_device(&mut buf)?;
        }
    }
    let mut p = lock(&ear.page);
    (p.done, p.said) = (true, Vec::new());
    Ok(client.stop_stream()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_itself() {
        let mut s = 1u32;
        let y: Vec<f32> = (0..9000).map(|_| { s = s.wrapping_mul(1664525).wrapping_add(1013904223); s as f32 / u32::MAX as f32 - 0.5 }).collect();
        // Another volume does not matter.
        let x: Vec<f32> = y[4321..4321 + PIECE].iter().map(|v| v * 0.3).collect();
        assert_eq!(find(&x, &y), Some(4321));
        let tone: Vec<f32> = (0..9000).map(|i| (i as f32 * 0.05).sin()).collect();
        assert_eq!(find(&tone[1000..1000 + PIECE], &tone), None);
    }
}
