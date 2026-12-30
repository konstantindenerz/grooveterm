//! Every knob and switch of both machines with its range and start value.

use Machine::*;
use Section::*;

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
/// Accents every note, not only the marked ones
pub const ACCENT_ALL: usize = 39;
pub const COUNT: usize = 40;

pub type Knobs = [i32; COUNT];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Machine {
    Bass,
    Drums,
}

impl Machine {
    pub const ALL: [Machine; 2] = [Bass, Drums];

    pub fn other(self) -> Self {
        if self == Bass { Drums } else { Bass }
    }

    pub fn name(self) -> &'static str {
        ["Bassline", "Drums"][self as usize]
    }
}

/// The digits 1 to 9 on both machines.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Section {
    Sound,
    Mods,
    Select,
    Clock,
    Shape,
    Out,
    Steps,
    Patterns,
    Track,
}

impl Section {
    pub const ALL: [Section; 9] = [Sound, Mods, Select, Clock, Shape, Out, Steps, Patterns, Track];

    pub fn digit(self) -> char {
        (b'1' + self as u8) as char
    }

    pub fn name(self, machine: Machine) -> &'static str {
        match (self, machine) {
            (Sound, Bass) => "SOUND",
            (Sound, Drums) => "VOICES",
            (Mods, _) => "MODS",
            (Select, _) => "SELECT",
            (Clock, _) => "CLOCK",
            (Shape, Bass) => "MODS II",
            (Shape, Drums) => "DIST",
            (Out, _) => "OUT",
            (Steps, _) => "STEPS",
            (Patterns, _) => "PATTERN",
            (Track, _) => "TRACK",
        }
    }
}

pub struct Control {
    /// Name in the session file
    pub key: &'static str,
    pub name: &'static str,
    pub section: Section,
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

    /// Value between 0 and 1
    pub fn turn(&self, value: i32) -> f32 {
        (value - self.min) as f32 / (self.max - self.min) as f32
    }

    pub fn show(&self, value: i32) -> String {
        match self.options.get(value as usize) {
            Some(option) => option.to_string(),
            None if self.min < 0 && value != 0 => format!("{value:+}"),
            None => format!("{value:02}"),
        }
    }
}

const fn knob(
    key: &'static str,
    name: &'static str,
    section: Section,
    start: i32,
    info: &'static str,
) -> Control {
    Control { key, name, section, min: 0, max: 99, start, options: &[], info }
}

const fn switch(
    key: &'static str,
    name: &'static str,
    section: Section,
    start: i32,
    options: &'static [&'static str],
    info: &'static str,
) -> Control {
    Control { key, name, section, min: 0, max: options.len() as i32 - 1, start, options, info }
}

#[rustfmt::skip]
pub static CONTROLS: [Control; COUNT] = [
    Control { min: -50, max: 50, ..knob("tune", "TUNE", Sound, 0, "Pitch of the whole pattern, one octave each way") },
    knob("cutoff", "CUTOFF", Sound, 42, "Where the filter rests. Low is dark"),
    knob("reso", "RESO", Sound, 96, "Whistle at the cutoff. Above 90 it chirps"),
    knob("envelope", "ENVELOPE", Sound, 80, "How far each note opens the filter"),
    knob("decay", "DECAY", Sound, 78, "How long the volume rings"),
    knob("accent", "ACCENT", Sound, 80, "How hard accented notes hit"),
    knob("soft_attack", "SOFT ATK", Mods, 8, "Softer start on plain notes"),
    knob("normal_decay", "NORM DEC", Mods, 58, "Filter fall time on plain notes. Length of the chirp"),
    knob("accent_decay", "ACC DEC", Mods, 48, "Filter fall time on accented notes"),
    knob("tracking", "TRACKING", Mods, 15, "Higher notes open the filter more"),
    knob("drive", "DRIVE", Mods, 50, "Level into the filter. 0 is silent, above 60 it growls and hides the chirp"),
    knob("slide", "SLIDE TIME", Shape, 10, "Glide time between slid notes"),
    knob("filter_fm", "FILTER FM", Shape, 0, "Output shakes the filter. Rough at the top"),
    switch("sub_osc", "SUB OSC", Select, 0, &["0", "LO", "MD", "HI"], "Adds a square three, two or one octave down"),
    switch("sweep_speed", "SWEEP SPD", Shape, 1, &["SLO", "NRM", "FST"], "How fast an accent opens the filter"),
    switch("accent_sweep", "ACC SWEEP", Shape, 1, &["0", "1", "2"], "Accents lift the filter and climb in a row. 0 is off, 2 has less whistle"),
    switch("muffler", "MUFFLER", Out, 0, &["0", "1", "2", "3"], "Clipping after the amp. 1 and 2 are soft, 3 is a fuzz pedal"),
    Control { min: 40, max: 240, ..knob("tempo", "TEMPO", Clock, 128, "Beats per minute") },
    Control { max: 60, ..knob("shuffle", "SHUFFLE", Clock, 12, "Delays every second 16th. Triplets stay even") },
    switch("mode", "MODE", Select, 0, &["PATT", "TRACK"], "Loop one pattern or play the track"),
    switch("waveform", "WAVEFORM", Select, 0, &["SAW", "SQUARE"], "Saw is bright, square is hollow"),
    knob("volume", "VOLUME", Out, 70, "Output level of the bassline"),
    knob("drum_accent", "ACCENT", Sound, 60, "How much louder accented steps are"),
    knob("bass_drum", "BASS DRUM", Sound, 80, "Level of the bass drum"),
    knob("snare", "SNARE", Sound, 68, "Level of the snare"),
    knob("toms", "TOMS", Sound, 70, "Level of both toms"),
    knob("cymbal_clap", "CYM/CLAP", Sound, 58, "Level of cymbal and clap"),
    knob("hi_hat", "HI HAT", Sound, 60, "Level of both hats"),
    knob("bd_tune", "BD TUNE", Mods, 38, "Pitch of the bass drum"),
    knob("bd_decay", "BD DECAY", Mods, 14, "Length of the bass drum"),
    knob("snappy", "SNAPPY", Mods, 55, "Noise in the snare"),
    knob("tom_tune", "TOM TUNE", Mods, 45, "Pitch of both toms"),
    knob("hat_decay", "HAT DEC", Mods, 38, "Length of both hats. Closed always cuts open"),
    switch("distortion", "DISTORTION", Shape, 0, &["OFF", "ON"], "Overdrives the whole kit"),
    switch("drum_mode", "MODE", Select, 0, &["PATT", "TRACK"], "Loop one pattern or play the track"),
    knob("dist_drive", "DRIVE", Shape, 45, "Amount of distortion"),
    knob("dist_tone", "TONE", Shape, 60, "Low is dark, high is sharp"),
    knob("dist_level", "LEVEL", Shape, 60, "Level after the distortion"),
    knob("drum_volume", "VOLUME", Out, 72, "Output level of the drums"),
    switch("accent_all", "ACCENT", Out, 0, &["OFF", "ON"], "Accents every note, whatever the pattern says"),
];

/// Controls of a section in the order the arrow keys visit them. Both machines share the clock.
pub fn controls_of(machine: Machine, section: Section) -> &'static [usize] {
    match (section, machine) {
        (Sound, Bass) => &[TUNE, CUTOFF, RESO, ENVELOPE, DECAY, ACCENT],
        (Sound, Drums) => &[DRUM_ACCENT, BD_LEVEL, SD_LEVEL, TOM_LEVEL, CYMBAL_LEVEL, HAT_LEVEL],
        (Mods, Bass) => &[SOFT_ATTACK, NORMAL_DECAY, ACCENT_DECAY, TRACKING, DRIVE],
        (Mods, Drums) => &[BD_TUNE, BD_DECAY, SNAPPY, TOM_TUNE, HAT_DECAY],
        (Select, Bass) => &[SUB_OSC, WAVEFORM, MODE],
        (Select, Drums) => &[DRUM_MODE],
        (Clock, _) => &[TEMPO, SHUFFLE],
        (Shape, Bass) => &[SLIDE, SWEEP_SPEED, ACCENT_SWEEP, FILTER_FM],
        (Shape, Drums) => &[DISTORTION, DIST_DRIVE, DIST_TONE, DIST_LEVEL],
        (Out, Bass) => &[VOLUME, MUFFLER, ACCENT_ALL],
        (Out, Drums) => &[DRUM_VOLUME],
        _ => &[],
    }
}

/// All controls of a machine, section by section.
pub fn all_controls(machine: Machine) -> impl Iterator<Item = usize> {
    Section::ALL.into_iter().flat_map(move |s| controls_of(machine, s)).copied()
}

pub fn start_values() -> Knobs {
    std::array::from_fn(|i| CONTROLS[i].start)
}
