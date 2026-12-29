//! Every knob and switch of both machines: where it sits, its range and its start value.

pub const TUNE: usize = 0;
pub const CUTOFF: usize = 1;
pub const RESO: usize = 2;
pub const ENVELOPE: usize = 3;
pub const DECAY: usize = 4;
pub const ACCENT: usize = 5;
pub const SOFT_ATTACK: usize = 6;
pub const NORMAL_DECAY: usize = 7;
pub const ACCENT_DECAY: usize = 8;
pub const TRACKING: usize = 9;
pub const DRIVE: usize = 10;
pub const SLIDE: usize = 11;
pub const FILTER_FM: usize = 12;
pub const SUB_OSC: usize = 13;
pub const SWEEP_SPEED: usize = 14;
pub const ACCENT_SWEEP: usize = 15;
pub const MUFFLER: usize = 16;
pub const TEMPO: usize = 17;
pub const SHUFFLE: usize = 18;
pub const MODE: usize = 19;
pub const WAVEFORM: usize = 20;
pub const VOLUME: usize = 21;
pub const DRUM_ACCENT: usize = 22;
pub const BD_LEVEL: usize = 23;
pub const SD_LEVEL: usize = 24;
pub const TOM_LEVEL: usize = 25;
pub const CYMBAL_LEVEL: usize = 26;
pub const HAT_LEVEL: usize = 27;
pub const BD_TUNE: usize = 28;
pub const BD_DECAY: usize = 29;
pub const SNAPPY: usize = 30;
pub const TOM_TUNE: usize = 31;
pub const HAT_DECAY: usize = 32;
pub const DISTORTION: usize = 33;
pub const DRUM_MODE: usize = 34;
pub const DIST_DRIVE: usize = 35;
pub const DIST_TONE: usize = 36;
pub const DIST_LEVEL: usize = 37;
pub const DRUM_VOLUME: usize = 38;
pub const COUNT: usize = 39;

pub type Knobs = [i32; COUNT];

pub struct Control {
    pub key: &'static str,
    pub name: &'static str,
    /// 1 to 9 on the bassline, 11 to 19 on the drums
    pub section: usize,
    pub x: i32,
    pub y: i32,
    pub min: i32,
    pub max: i32,
    pub start: i32,
    /// Labels of the positions. Empty for knobs
    pub options: &'static [&'static str],
    pub info: &'static str,
}

impl Control {
    pub fn is_switch(&self) -> bool {
        !self.options.is_empty()
    }

    pub fn width(&self) -> i32 {
        if matches!(self.name, "TEMPO" | "VOLUME") { 10 } else { 8 }
    }
}

const fn knob(
    key: &'static str,
    name: &'static str,
    section: usize,
    x: i32,
    y: i32,
    start: i32,
    info: &'static str,
) -> Control {
    Control { key, name, section, x, y, min: 0, max: 99, start, options: &[], info }
}

const fn switch(
    key: &'static str,
    name: &'static str,
    section: usize,
    y: i32,
    start: i32,
    options: &'static [&'static str],
    info: &'static str,
) -> Control {
    let x = if section == 5 { 77 } else { 2 };
    let max = options.len() as i32 - 1;
    Control { key, name, section, x, y, min: 0, max, start, options, info }
}

#[rustfmt::skip]
pub static CONTROLS: [Control; COUNT] = [
    Control { min: -50, max: 50, ..knob("tune", "TUNE", 1, 1, 2, 0, "Pitch of the whole pattern, one octave each way") },
    knob("cutoff", "CUTOFF", 1, 10, 2, 42, "Where the filter rests. Low is dark"),
    knob("reso", "RESO", 1, 19, 2, 92, "Whistle at the cutoff. High makes it chirp"),
    knob("envelope", "ENVELOPE", 1, 28, 2, 80, "How far each note opens the filter"),
    knob("decay", "DECAY", 1, 37, 2, 78, "How long the volume rings"),
    knob("accent", "ACCENT", 1, 46, 2, 80, "How hard accented notes hit"),
    knob("soft_attack", "SOFT ATK", 2, 68, 2, 8, "Softer start on plain notes"),
    knob("normal_decay", "NORM DEC", 2, 77, 2, 58, "Filter fall time on plain notes. Length of the chirp"),
    knob("accent_decay", "ACC DEC", 2, 86, 2, 48, "Filter fall time on accented notes"),
    knob("tracking", "TRACKING", 2, 95, 2, 15, "Higher notes open the filter more"),
    knob("drive", "DRIVE", 2, 104, 2, 50, "Level into the filter. Above 60 it growls and hides the chirp"),
    knob("slide", "SLIDE", 2, 67, 9, 10, "Glide time between slid notes"),
    knob("filter_fm", "FILTER FM", 2, 90, 9, 0, "Output shakes the filter. Rough at the top"),
    switch("sub_osc", "SUB OSC", 3, 8, 0, &["0", "LO", "MD", "HI"], "Adds a square three, two or one octave down"),
    switch("sweep_speed", "SWEEP SPD", 5, 8, 1, &["SLO", "NRM", "FST"], "How fast an accent opens the filter"),
    switch("accent_sweep", "ACC SWEEP", 5, 10, 1, &["0", "1", "2"], "Extra filter rise on accents. Accents in a row climb"),
    switch("muffler", "MUFFLER", 5, 12, 0, &["0", "1", "2"], "Soft clipping after the amp"),
    Control { min: 40, max: 240, ..knob("tempo", "TEMPO", 4, 16, 9, 128, "Beats per minute") },
    Control { max: 60, ..knob("shuffle", "SHUFFLE", 4, 27, 9, 12, "Delays every second step") },
    switch("mode", "MODE", 3, 12, 0, &["PATT", "TRACK"], "Loop one pattern or play the track"),
    switch("waveform", "WAVEFORM", 3, 10, 0, &["SAW", "SQUARE"], "Saw is bright, square is hollow"),
    knob("volume", "VOLUME", 6, 100, 9, 70, "Output level of the bassline"),
    knob("drum_accent", "ACCENT", 11, 1, 2, 60, "How much louder accented steps are"),
    knob("bass_drum", "BASS DRUM", 11, 10, 2, 80, "Level of the bass drum"),
    knob("snare", "SNARE", 11, 19, 2, 68, "Level of the snare"),
    knob("toms", "TOMS", 11, 28, 2, 70, "Level of both toms"),
    knob("cymbal_clap", "CYM/CLAP", 11, 37, 2, 58, "Level of cymbal and clap"),
    knob("hi_hat", "HI HAT", 11, 46, 2, 60, "Level of both hats"),
    knob("bd_tune", "BD TUNE", 12, 68, 2, 40, "Pitch of the bass drum"),
    knob("bd_decay", "BD DECAY", 12, 77, 2, 42, "Length of the bass drum"),
    knob("snappy", "SNAPPY", 12, 86, 2, 55, "Noise in the snare"),
    knob("tom_tune", "TOM TUNE", 12, 95, 2, 45, "Pitch of both toms"),
    knob("hat_decay", "HAT DEC", 12, 104, 2, 38, "Length of both hats. Closed always cuts open"),
    switch("distortion", "DISTORTION", 13, 8, 0, &["OFF", "ON"], "Puts the distortion in front of the volume"),
    switch("drum_mode", "MODE", 13, 11, 0, &["PATT", "TRACK"], "Loop one pattern or play the track"),
    knob("dist_drive", "DRIVE", 15, 67, 9, 45, "Amount of distortion"),
    knob("dist_tone", "TONE", 15, 77, 9, 60, "Low is dark, high is sharp"),
    knob("dist_level", "LEVEL", 15, 87, 9, 60, "Level after the distortion"),
    knob("drum_volume", "VOLUME", 16, 100, 9, 72, "Output level of the drums"),
];

/// Controls of a section in the order the arrow keys visit them.
pub fn section(s: usize) -> &'static [usize] {
    match s {
        1 => &[TUNE, CUTOFF, RESO, ENVELOPE, DECAY, ACCENT],
        2 => &[SOFT_ATTACK, NORMAL_DECAY, ACCENT_DECAY, TRACKING, DRIVE, SLIDE, FILTER_FM],
        3 => &[SUB_OSC, WAVEFORM, MODE],
        4 | 14 => &[TEMPO, SHUFFLE],
        5 => &[SWEEP_SPEED, ACCENT_SWEEP, MUFFLER],
        6 => &[VOLUME],
        11 => &[DRUM_ACCENT, BD_LEVEL, SD_LEVEL, TOM_LEVEL, CYMBAL_LEVEL, HAT_LEVEL],
        12 => &[BD_TUNE, BD_DECAY, SNAPPY, TOM_TUNE, HAT_DECAY],
        13 => &[DISTORTION, DRUM_MODE],
        15 => &[DIST_DRIVE, DIST_TONE, DIST_LEVEL],
        16 => &[DRUM_VOLUME],
        _ => &[],
    }
}

pub fn start_values() -> Knobs {
    std::array::from_fn(|i| CONTROLS[i].start)
}
