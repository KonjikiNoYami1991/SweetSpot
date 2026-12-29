//! Channel positions and the layout used for each channel count.
pub const FL: usize = 0;
pub const FR: usize = 1;
pub const FC: usize = 2;
pub const LFE: usize = 3;
pub const BL: usize = 4;
pub const BR: usize = 5;
pub const SL: usize = 6;
pub const SR: usize = 7;
pub const TFL: usize = 8;
pub const TFR: usize = 9;
pub const TBL: usize = 10;
pub const TBR: usize = 11;
pub const NB: usize = 12;
pub const SPEAKERS: [&str; NB] = ["FL", "FR", "FC", "LFE", "BL", "BR", "SL", "SR", "TFL", "TFR", "TBL", "TBR"];

pub fn layout_for(n: usize) -> &'static [usize] {
    match n {
        1 => &[FC],
        2 => &[FL, FR],
        3 => &[FL, FR, FC],
        4 => &[FL, FR, BL, BR],
        5 => &[FL, FR, FC, SL, SR],
        0 | 6 | 7 => &[FL, FR, FC, LFE, SL, SR],
        8 => &[FL, FR, FC, LFE, BL, BR, SL, SR],
        9 | 10 => &[FL, FR, FC, LFE, SL, SR, TFL, TFR, TBL, TBR],
        _ => &[FL, FR, FC, LFE, BL, BR, SL, SR, TFL, TFR, TBL, TBR],
    }
}

pub fn name_of(n: usize) -> &'static str {
    match n {
        1 => "1.0",
        2 => "2.0",
        3 => "3.0",
        4 => "4.0",
        5 => "5.0",
        6 => "5.1",
        7 => "6.1",
        8 => "7.1",
        10 => "5.1.4",
        12 => "7.1.4",
        _ => "?",
    }
}
