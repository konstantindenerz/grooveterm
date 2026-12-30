//! Patterns, chains and knob positions. Plain data, copied whole to the audio thread.

use crate::controls::*;

pub const STEPS: usize = 16;
pub const PATTERNS: usize = 8;
pub const MAX_CHAIN: usize = 14;

/// Drum voices. Row 0 is the accent, the rest make sound.
pub const VOICES: [(&str, &str); 9] = [
    ("AC", "ACCENT"),
    ("BD", "BASS DRUM"),
    ("SD", "SNARE"),
    ("LT", "LOW TOM"),
    ("HT", "HIGH TOM"),
    ("CY", "CYMBAL"),
    ("CP", "CLAP"),
    ("OH", "OPEN HAT"),
    ("CH", "CLOSED HAT"),
];

// Rows of a drum pattern, in the order of [`VOICES`]. Row 0 holds the accents
pub const BD: usize = 1;
pub const SD: usize = 2;
pub const LT: usize = 3;
pub const HT: usize = 4;
pub const CY: usize = 5;
pub const CP: usize = 6;
pub const OH: usize = 7;
pub const CH: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gate {
    Note,
    Tie,
    Rest,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Step {
    /// 0 to 12, C to C
    pub note: i8,
    pub octave: i8,
    pub accent: bool,
    pub slide: bool,
    pub gate: Gate,
}

impl Step {
    pub const REST: Step = Step { note: 0, octave: 0, accent: false, slide: false, gate: Gate::Rest };

    pub fn semitone(&self) -> i32 {
        self.note as i32 + self.octave as i32 * 12
    }

    pub fn is_note(&self) -> bool {
        self.gate == Gate::Note
    }

    /// Normal, up, down
    pub fn next_octave(&mut self) {
        self.octave = if self.octave == 1 { -1 } else { self.octave + 1 };
    }
}

pub type BassPattern = [Step; STEPS];
/// One bit per step for each voice
pub type DrumPattern = [u16; VOICES.len()];

/// Length and scale of a pattern.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Timing {
    /// 1 to 16
    pub steps: usize,
    /// Three steps to the beat instead of four
    pub triplets: bool,
}

impl Timing {
    /// Length of a step
    pub fn beats(&self) -> f64 {
        if self.triplets { 1.0 / 3.0 } else { 0.25 }
    }
}

impl Default for Timing {
    fn default() -> Self {
        Timing { steps: STEPS, triplets: false }
    }
}

/// Bassline knobs a step can hold a value for
pub const LOCKABLE: [usize; 8] = [CUTOFF, RESO, ENVELOPE, DECAY, ACCENT, NORMAL_DECAY, ACCENT_DECAY, DRIVE];

/// Knob positions that count for one step only, in the order of [`LOCKABLE`].
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Locks([Option<i8>; LOCKABLE.len()]);

impl Locks {
    pub fn get(&self, control: usize) -> Option<i32> {
        let i = LOCKABLE.iter().position(|c| *c == control)?;
        self.0[i].map(i32::from)
    }

    /// Controls that cannot be locked are ignored.
    pub fn set(&mut self, control: usize, value: i32) {
        if let Some(i) = LOCKABLE.iter().position(|c| *c == control) {
            self.0[i] = Some(value as i8);
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, i32)> {
        LOCKABLE.into_iter().zip(self.0).filter_map(|(control, v)| Some((control, v? as i32)))
    }

    pub fn is_empty(&self) -> bool {
        *self == Locks::default()
    }

    pub fn apply(&self, mut knobs: Knobs) -> Knobs {
        for (control, value) in self.iter() {
            knobs[control] = value;
        }
        knobs
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Chain {
    pub slots: [u8; MAX_CHAIN],
    pub len: usize,
}

impl Chain {
    pub fn new(patterns: &[u8]) -> Self {
        let mut slots = [0; MAX_CHAIN];
        let len = patterns.len().clamp(1, MAX_CHAIN);
        for (slot, p) in slots.iter_mut().zip(patterns) {
            *slot = (*p).min(PATTERNS as u8 - 1);
        }
        Chain { slots, len }
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.slots[..self.len]
    }

    pub fn insert(&mut self, at: usize) {
        if self.len < MAX_CHAIN {
            self.slots.copy_within(at..self.len, at + 1);
            self.len += 1;
        }
    }

    pub fn remove(&mut self, at: usize) {
        if self.len > 1 {
            self.slots.copy_within(at + 1..self.len, at);
            self.len -= 1;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Song {
    pub knobs: Knobs,
    pub bass: [BassPattern; PATTERNS],
    pub drums: [DrumPattern; PATTERNS],
    /// For each machine and pattern
    pub timing: [[Timing; PATTERNS]; 2],
    pub locks: [[Locks; STEPS]; PATTERNS],
    pub chains: [Chain; 2],
    pub accent_all: bool,
    pub voice_muted: [bool; VOICES.len()],
    pub machine_muted: [bool; 2],
}

impl Song {
    /// Follows its chain instead of looping one pattern
    pub fn in_track_mode(&self, machine: Machine) -> bool {
        self.knobs[[MODE, DRUM_MODE][machine as usize]] == 1
    }
}

impl Default for Song {
    fn default() -> Self {
        let bass = [
            "0 0^ 0a - 3s 0 12a 0_ 0 10s 7 - 0a 0^s 3 0_",
            "0a ~ 12s 0 - 7 0 10as 12 0 - 3 5s 3a 0 0_",
            "0 - 0^a 0 0 - 5s 6 7a - 0 0^ - 10s 12 0",
            "0_ 0_ 12a 0 3 0_s 0 - 8a 7s 3 0 0_ - 10a 0",
            "0a 0s 12 0 1as 0 0^ - 0a 6s 7 0 1 0^as 0 -",
            "0 3 7 12a 0^s 12 7 3 0 3s 8 12a 8 7s 3 0",
            "",
            "",
        ];
        let drums = [
            "BD x...x...x...x... CP ....x.......x... CH x...x...x...x..x OH ..x...x...x...x. AC ....x.......x...",
            "BD x..x..x...x..x.. SD ....x.......x..x CH x.xxx.xxx.xxx.xx LT ..........x..... HT .............x.. AC x...x...x...x...",
            "BD x.x.......xx.... SD ....x..x.x..x... CH x.x.x...x.x.x... OH ......x.......x. AC ....x.......x...",
            "BD x...x...x...x... SD ....x.......xxxx HT ......xx........ LT ........xx.x.... CY x............... CH ..x...x...x...x. AC x...........x..x",
            "BD x...x...x...x..x SD ....x.......x... CH xxxxxxxxxxxxxxxx CY x............... AC ..x...x...x...x.",
            "BD x.....x...x..... CP ....x.......x... CH ..x...x...x...x. LT .......x.......x",
            "",
            "",
        ];
        Song {
            knobs: start_values(),
            bass: bass.map(parse_bass),
            drums: drums.map(parse_drums),
            timing: [[Timing::default(); PATTERNS]; 2],
            locks: [[Locks::default(); STEPS]; PATTERNS],
            chains: [Chain::new(&[0, 0, 1, 0, 2, 2, 3, 1]); 2],
            accent_all: false,
            voice_muted: [false; VOICES.len()],
            machine_muted: [false; 2],
        }
    }
}

/// Semitone, then `^` or `_` for the octave, `a` accent, `s` slide. `-` rests, `~` ties.
pub fn parse_bass(text: &str) -> BassPattern {
    let mut pattern = [Step::REST; STEPS];
    for (step, word) in pattern.iter_mut().zip(text.split_whitespace()) {
        let digits = word.find(|c: char| !c.is_ascii_digit()).unwrap_or(word.len());
        *step = Step {
            note: word[..digits].parse::<u32>().unwrap_or(0).min(12) as i8,
            octave: word.contains('^') as i8 - word.contains('_') as i8,
            accent: word.contains('a'),
            slide: word.contains('s'),
            gate: match word.as_bytes()[0] {
                b'-' => Gate::Rest,
                b'~' => Gate::Tie,
                _ => Gate::Note,
            },
        };
    }
    pattern
}

pub fn format_bass(pattern: &BassPattern) -> String {
    let word = |s: &Step| match s.gate {
        Gate::Rest => "-".into(),
        Gate::Tie => "~".into(),
        Gate::Note => {
            let octave = ["_", "", "^"][(s.octave + 1) as usize];
            let (accent, slide) = (if s.accent { "a" } else { "" }, if s.slide { "s" } else { "" });
            format!("{}{octave}{accent}{slide}", s.note)
        }
    };
    pattern.iter().map(word).collect::<Vec<_>>().join(" ")
}

pub fn parse_drums(text: &str) -> DrumPattern {
    let mut pattern = DrumPattern::default();
    let mut words = text.split_whitespace();
    while let (Some(name), Some(hits)) = (words.next(), words.next()) {
        if let Some(v) = VOICES.iter().position(|(short, _)| *short == name) {
            pattern[v] = parse_hits(hits);
        }
    }
    pattern
}

pub fn parse_hits(text: &str) -> u16 {
    text.bytes().take(STEPS).enumerate().fold(0, |bits, (i, c)| bits | ((c == b'x') as u16) << i)
}

pub fn format_hits(row: u16) -> String {
    (0..STEPS).map(|i| if row >> i & 1 == 1 { 'x' } else { '.' }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_bass_notation() {
        let p = parse_bass("12as 0_ ~ - 3^");
        assert_eq!(p[0], Step { note: 12, octave: 0, accent: true, slide: true, gate: Gate::Note });
        assert_eq!(p[1].semitone(), -12);
        assert_eq!(p[2].gate, Gate::Tie);
        assert_eq!(p[3], Step::REST);
        assert_eq!(p[4].semitone(), 15);
        assert_eq!(p[5], Step::REST);
    }

    #[test]
    fn chain_keeps_at_least_one_slot() {
        let mut c = Chain::new(&[1, 2, 3]);
        c.insert(1);
        assert_eq!(c.as_slice(), [1, 2, 2, 3]);
        for _ in 0..9 {
            c.remove(0);
        }
        assert_eq!(c.as_slice(), [3]);
    }
}
