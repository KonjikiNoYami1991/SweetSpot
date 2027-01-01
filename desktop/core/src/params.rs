//! Settings as the interface sends them, and the routing table. Mirrors `lib/defaults.js`.
use crate::layout::*;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Mixer,
    Matrix,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpMode {
    Off,
    Copy,
    Surround,
    FreeSurround,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownMode {
    Adaptive,
    Standard,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Raw {
    profile: String,
    engine: Engine,
    volume: f64,
    width: f64,
    limiter: bool,
    sync_delay: f64,
    level_on: bool,
    level_target: f64,
    level_max: f64,
    down_mode: DownMode,
    down_front: f64,
    down_center: f64,
    down_rear: f64,
    down_lfe: f64,
    down_invert: bool,
    normalize: bool,
    up_mode: UpMode,
    up_center: f64,
    up_rear: f64,
    front_in_rear: f64,
    rear_in_front: f64,
    up_invert: bool,
    up_height: f64,
    rear_delay: f64,
    fs_center: f64,
    fs_shift: f64,
    fs_depth: f64,
    fs_wrap: f64,
    fs_focus: f64,
    fs_front_sep: f64,
    fs_rear_sep: f64,
    use_sub: bool,
    sub_volume: f64,
    sub_up_volume: f64,
    bass_redir: bool,
    bass_freq: f64,
    sat_intact: bool,
    matrix: Vec<Vec<f64>>,
    matrix_normalize: bool,
    calibration: HashMap<String, [f64; 2]>,
}

impl Default for Raw {
    fn default() -> Self {
        Raw {
            profile: "stereo".into(),
            engine: Engine::Mixer,
            volume: 0.0,
            width: 1.0,
            limiter: true,
            sync_delay: 0.0,
            level_on: false,
            level_target: -20.0,
            level_max: 6.0,
            down_mode: DownMode::Adaptive,
            down_front: 1.0,
            down_center: 0.71,
            down_rear: 0.71,
            down_lfe: 0.0,
            down_invert: false,
            normalize: true,
            up_mode: UpMode::FreeSurround,
            up_center: 0.7,
            up_rear: 0.8,
            front_in_rear: 0.2,
            rear_in_front: 0.0,
            up_invert: false,
            up_height: 0.5,
            rear_delay: 0.0,
            fs_center: 0.7,
            fs_shift: 0.0,
            fs_depth: 1.0,
            fs_wrap: 90.0,
            fs_focus: 0.0,
            fs_front_sep: 1.0,
            fs_rear_sep: 1.0,
            use_sub: true,
            sub_volume: 1.0,
            sub_up_volume: 0.5,
            bass_redir: false,
            bass_freq: 90.0,
            sat_intact: false,
            matrix: (0..NB).map(|o| (0..8).map(|i| (o == i) as u8 as f64).collect()).collect(),
            matrix_normalize: true,
            calibration: HashMap::new(),
        }
    }
}

/// Everything the audio thread needs. `Copy`, so handing it over never allocates.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(from = "Raw")]
pub struct Params {
    pub profile: Profile,
    pub engine: Engine,
    pub volume: f64,
    pub width: f64,
    pub limiter: bool,
    /// Milliseconds on everything, for sound that comes before the picture.
    pub sync_delay: f64,
    pub level_on: bool,
    pub level_target: f64,
    pub level_max: f64,
    pub down_mode: DownMode,
    pub down_front: f64,
    pub down_center: f64,
    pub down_rear: f64,
    pub down_lfe: f64,
    pub down_invert: bool,
    pub normalize: bool,
    pub up_mode: UpMode,
    pub up_center: f64,
    pub up_rear: f64,
    pub front_in_rear: f64,
    pub rear_in_front: f64,
    pub up_invert: bool,
    pub up_height: f64,
    pub rear_delay: f64,
    pub fs_center: f64,
    pub fs_shift: f64,
    pub fs_depth: f64,
    pub fs_wrap: f64,
    pub fs_focus: f64,
    pub fs_front_sep: f64,
    pub fs_rear_sep: f64,
    pub use_sub: bool,
    pub sub_volume: f64,
    pub sub_up_volume: f64,
    pub bass_redir: bool,
    pub bass_freq: f64,
    pub sat_intact: bool,
    pub matrix: [[f64; 8]; NB],
    pub matrix_normalize: bool,
    /// [dB, ms] per speaker.
    pub calibration: [[f64; 2]; NB],
}

impl Default for Params {
    fn default() -> Self {
        Raw::default().into()
    }
}

impl From<Raw> for Params {
    fn from(r: Raw) -> Self {
        // The interface already checks ranges; this only stops a damaged file from hurting ears.
        let c = |v: f64, a: f64, b: f64| if v.is_finite() { v.clamp(a, b) } else { a.max(0.0).min(b) };
        let mut matrix = [[0.0; 8]; NB];
        for (o, row) in r.matrix.iter().take(NB).enumerate() {
            for (i, v) in row.iter().take(8).enumerate() {
                matrix[o][i] = c(*v, -2.0, 2.0);
            }
        }
        let mut calibration = [[0.0; 2]; NB];
        for (i, name) in SPEAKERS.iter().enumerate() {
            if let Some([db, ms]) = r.calibration.get(*name) {
                calibration[i] = [c(*db, -12.0, 6.0), c(*ms, 0.0, 30.0)];
            }
        }
        Params {
            profile: Profile::from_key(&r.profile),
            engine: r.engine,
            volume: c(r.volume, -24.0, 12.0),
            width: c(r.width, 0.0, 2.0),
            limiter: r.limiter,
            sync_delay: c(r.sync_delay, 0.0, 300.0),
            level_on: r.level_on,
            level_target: c(r.level_target, -30.0, -14.0),
            level_max: c(r.level_max, 0.0, 12.0),
            down_mode: r.down_mode,
            down_front: c(r.down_front, 0.0, 2.0),
            down_center: c(r.down_center, 0.0, 2.0),
            down_rear: c(r.down_rear, 0.0, 2.0),
            down_lfe: c(r.down_lfe, 0.0, 2.0),
            down_invert: r.down_invert,
            normalize: r.normalize,
            up_mode: r.up_mode,
            up_center: c(r.up_center, 0.0, 2.0),
            up_rear: c(r.up_rear, 0.0, 2.0),
            front_in_rear: c(r.front_in_rear, 0.0, 1.0),
            rear_in_front: c(r.rear_in_front, 0.0, 1.0),
            up_invert: r.up_invert,
            up_height: c(r.up_height, 0.0, 1.0),
            rear_delay: c(r.rear_delay, 0.0, 40.0),
            fs_center: c(r.fs_center, 0.0, 1.0),
            fs_shift: c(r.fs_shift, -1.0, 1.0),
            fs_depth: c(r.fs_depth, 0.0, 5.0),
            fs_wrap: c(r.fs_wrap, 0.0, 360.0),
            fs_focus: c(r.fs_focus, -1.0, 1.0),
            fs_front_sep: c(r.fs_front_sep, 0.0, 2.0),
            fs_rear_sep: c(r.fs_rear_sep, 0.0, 2.0),
            use_sub: r.use_sub,
            sub_volume: c(r.sub_volume, 0.0, 2.0),
            sub_up_volume: c(r.sub_up_volume, 0.0, 2.0),
            bass_redir: r.bass_redir,
            bass_freq: c(r.bass_freq, 40.0, 200.0),
            sat_intact: r.sat_intact,
            matrix,
            matrix_normalize: r.matrix_normalize,
            calibration,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Profile {
    Stereo,
    S21,
    S30,
    S31,
    Quad,
    S41,
    S50,
    S51,
    S71,
    Soundbar,
    S514,
    S714,
    Headphones,
    Headset71,
}

/// What goes to the device: `device` channels, `bus` channels mixed before them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Route {
    pub device: usize,
    pub bus: usize,
    pub virtual_: bool,
    pub short: bool,
    pub name: &'static str,
    pub speakers: &'static [usize],
    pub ends: &'static [usize],
    pub max: usize,
}

impl Profile {
    pub fn from_key(k: &str) -> Self {
        use Profile::*;
        match k {
            "s21" => S21,
            "s30" => S30,
            "s31" => S31,
            "quad" => Quad,
            "s41" => S41,
            "s50" => S50,
            "s51" => S51,
            "s71" => S71,
            "soundbar" => Soundbar,
            "s514" => S514,
            "s714" => S714,
            "headphones" => Headphones,
            "headset71" => Headset71,
            _ => Stereo,
        }
    }
    /// `max`: channels the device accepts.
    pub fn route(self, max: usize) -> Route {
        use Profile::*;
        let max = max.max(1);
        let want: &[usize] = match self {
            Stereo | Headphones => &[2],
            S21 | S30 | S31 | S50 | S51 => &[6, 2],
            Quad => &[4, 2],
            S41 => &[6, 4, 2],
            S71 | Soundbar | Headset71 => &[8, 6, 2],
            S514 => &[10, 8, 6, 2],
            S714 => &[12, 10, 8, 6, 2],
        };
        let only: Option<(&'static str, &'static [usize])> = match self {
            S21 => Some(("2.1", &[FL, FR, LFE])),
            S30 => Some(("3.0", &[FL, FR, FC])),
            S31 => Some(("3.1", &[FL, FR, FC, LFE])),
            S41 => Some(("4.1", &[FL, FR, LFE, SL, SR])),
            S50 => Some(("5.0", &[FL, FR, FC, SL, SR])),
            _ => None,
        };
        let device = want.iter().copied().find(|n| *n <= max).unwrap_or(max.min(2));
        let part = only.filter(|_| device == 6);
        let virtual_ = self == Headphones;
        let bus = if virtual_ { 12 } else { device };
        let enough = if self == Soundbar { 6 } else { want[0] };
        Route {
            device,
            bus,
            virtual_,
            short: device < enough,
            name: part.map_or(name_of(device), |p| p.0),
            speakers: part.map_or(layout_for(bus), |p| p.1),
            ends: part.map_or(layout_for(device), |p| p.1),
            max,
        }
    }
}
