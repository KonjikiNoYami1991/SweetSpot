//! MPC-HC (the player of K-Lite) and MPC-BE. Their remote control only serves the program that started
//! them, so we use what their menu does: 10 ms more, 10 ms less. They answer in the status bar with the
//! delay now in force, which is how we know that our requests arrive, and when a new file begins again
//! from nothing.
use super::*;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASSES: [PCWSTR; 2] = [windows::core::w!("MediaPlayerClassicW"), windows::core::w!("MPC-BE")];
const MORE: usize = 905;
const LESS: usize = 906;
const STEP: i64 = 10;
/// Music is told by its name, since the window does not say whether there is a picture.
const MUSIC: [&str; 16] = [".mp3", ".flac", ".m4a", ".aac", ".ogg", ".opus", ".wav", ".wma", ".ape", ".wv", ".mka", ".ac3", ".dts", ".dsf", ".aiff", ".cue"];

fn send(w: HWND, msg: u32, a: usize, b: isize) -> Option<usize> {
    let mut r = 0;
    // SAFETY: the pointers in `a` and `b` outlive the call, which ends within a fifth of a second.
    let ok = unsafe { SendMessageTimeoutW(w, msg, WPARAM(a), LPARAM(b), SMTO_ABORTIFHUNG, 200, Some(&mut r)) };
    (ok.0 != 0).then_some(r)
}
fn text(w: HWND) -> String {
    let mut buf = [0u16; 512];
    let n = send(w, WM_GETTEXT, buf.len(), PWSTR(buf.as_mut_ptr()).0 as isize).unwrap_or(0).min(buf.len());
    String::from_utf16_lossy(&buf[..n])
}
fn inside(w: Option<HWND>, class: PCWSTR) -> Vec<HWND> {
    let mut out = Vec::new();
    let mut last = None;
    // SAFETY: handles may go stale, and then the call fails.
    while let Ok(h) = unsafe { FindWindowExW(w, last, class, None) } {
        if h.is_invalid() || out.len() > 200 {
            break;
        }
        out.push(h);
        last = Some(h);
    }
    out
}
/// Everything written in the bars of the window.
fn written(w: HWND) -> Vec<(isize, String)> {
    inside(Some(w), PCWSTR::null()).into_iter().flat_map(|c| std::iter::once(c).chain(inside(Some(c), PCWSTR::null()))).map(|c| (c.0 as isize, text(c))).filter(|(_, t)| !t.is_empty()).collect()
}
/// The number in "Audio delay: -50 ms", in any language. Times, such as 00:12, are something else.
pub fn number(s: &str) -> Option<i64> {
    let c: Vec<char> = s.chars().collect();
    if c.windows(3).any(|w| w[0].is_ascii_digit() && w[1] == ':' && w[2].is_ascii_digit()) {
        return None;
    }
    let end = c.iter().rposition(|x| x.is_ascii_digit())? + 1;
    let start = c[..end].iter().rposition(|x| !x.is_ascii_digit()).map_or(0, |i| i + 1);
    let n: i64 = c[start..end].iter().collect::<String>().parse().ok()?;
    (n % STEP == 0).then_some(if start > 0 && matches!(c[start - 1], '-' | '−') { -n } else { n })
}

struct Window {
    at: isize,
    title: String,
    /// How much earlier we made the sound, and the delay the player named last.
    ours: i64,
    said: Option<i64>,
    /// It did not answer: this file is left alone.
    mute: bool,
}
#[derive(Default)]
pub struct Mpc(Vec<Window>);
impl Mpc {
    /// Keeps the sound early in every window that is treated. Returns what is in force.
    pub fn step(&mut self, ms: i64, rules: &Rules) -> Option<i64> {
        let open: Vec<HWND> = CLASSES.iter().flat_map(|c| inside(None, *c)).collect();
        self.0.retain(|w| open.iter().any(|h| h.0 as isize == w.at));
        for h in open {
            let title = text(h);
            let i = self.0.iter().position(|w| w.at == h.0 as isize).unwrap_or_else(|| {
                self.0.push(Window { at: h.0 as isize, title: String::new(), ours: 0, said: None, mute: false });
                self.0.len() - 1
            });
            let w = &mut self.0[i];
            let fresh = w.title != title;
            if fresh {
                (w.title, w.mute) = (title, false);
            }
            let low = w.title.to_lowercase();
            // With nothing open the title is the player's name alone.
            let idle = ["mpc-hc", "mpc-be", "media player classic"].iter().any(|n| low.starts_with(n));
            let mut pid = 0;
            // SAFETY: writes one number.
            unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
            let film = !idle && !MUSIC.iter().any(|e| low.contains(e));
            let treated = backend::name_of(pid).is_some_and(|n| rules.treats(&n));
            let want = if film && treated { (ms as f64 / STEP as f64).round() as i64 * STEP } else { 0 };
            if idle {
                (w.ours, w.said) = (0, None);
            }
            // After a change of title, one step tells whether the delay began again.
            let mut check = fresh && w.ours != 0;
            while !w.mute && (w.ours != want || check) {
                let by = if w.ours < want || (w.ours == want && check) { -STEP } else { STEP };
                let Some(now) = nudge(h, by) else {
                    w.mute = true;
                    break;
                };
                if w.said.is_some_and(|s| s + by != now) || w.said.is_none() {
                    w.ours = 0; // it began again
                }
                w.ours -= by;
                w.said = Some(now);
                check = false;
            }
        }
        self.0.iter().map(|w| w.ours).max().filter(|m| *m > 0)
    }
}
/// One step. Returns the delay the player says is in force.
fn nudge(h: HWND, by: i64) -> Option<i64> {
    let before = written(h);
    send(h, WM_COMMAND, if by > 0 { MORE } else { LESS }, 0)?;
    for _ in 0..20 {
        if let Some(n) = written(h).into_iter().filter(|t| !before.contains(t)).find_map(|(_, t)| number(&t)) {
            return Some(n);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_answer() {
        let n = super::number;
        assert_eq!((n("Audio delay: -50 ms"), n("Ritardo audio: 120 ms"), n("音频延迟：-10 毫秒"), n("Audio Delay: 0ms")), (Some(-50), Some(120), Some(-10), Some(0)));
        assert_eq!((n("00:10 / 01:20"), n("Playing"), n("H264 1920")), (None, None, Some(1920)));
    }
}
