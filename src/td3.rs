//! Bassline patterns of the Behringer TD-3 as system exclusive messages.
//!
//! The format is described in Brad Isbell's unofficial MIDI notes, https://303patterns.com/td3-midi.html,
//! and in the design notes of TD-3-Commander, https://github.com/mattWoolly/TD-3-Commander.

use crate::midi;
use rack::{BassPattern, Gate, STEPS, Step, Timing};
use std::fmt;
use std::time::Duration;

const HEADER: [u8; 7] = [0xf0, 0x00, 0x20, 0x32, 0x00, 0x01, 0x0a];
const REQUEST: u8 = 0x77;
const PATTERN: u8 = 0x78;
const END: u8 = 0xf7;
const WRITTEN: [u8; 3] = [0x01, 0x00, 0x00];
/// Values in a pattern, each sent as two halves
const VALUES: usize = 56;

const PITCHES: usize = 1;
const ACCENTS: usize = 17;
const SLIDES: usize = 33;
const TRIPLETS: usize = 49;
const LENGTH: usize = 50;
const NOTES: usize = 52;
const RESTS: usize = 54;

/// Set if a note was entered with the upper C key
const UPPER_C: u8 = 0x80;
/// C without octave, also what unused entries hold
const C: u8 = 24;

/// Place in the memory: group 1 to 4, half A or B, pattern 1 to 8, written like `1A3`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Slot {
    group: u8,
    pattern: u8,
}

impl fmt::Display for Slot {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let half = if self.pattern < 8 { 'A' } else { 'B' };
        write!(f, "{}{half}{}", self.group + 1, self.pattern % 8 + 1)
    }
}

impl std::str::FromStr for Slot {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let digit = |c: u8, last: u8| (b'1'..=last).contains(&c).then(|| c - b'1');
        let slot = match *text.to_uppercase().as_bytes() {
            [group, half @ (b'A' | b'B'), pattern] => digit(group, b'4')
                .zip(digit(pattern, b'8'))
                .map(|(group, pattern)| Slot { group, pattern: pattern + if half == b'B' { 8 } else { 0 } }),
            _ => None,
        };
        slot.ok_or(format!("{text:?} is no TD-3 pattern, they are called 1A1 to 4B8"))
    }
}

/// The values of a pattern as they are in the memory. Fields we do not know stay as they were.
#[derive(Clone, PartialEq, Debug)]
pub struct Memory([u8; VALUES]);

impl Memory {
    pub fn parse(message: &[u8]) -> Result<Self, String> {
        let body = message
            .strip_prefix(&HEADER)
            .and_then(|m| m.strip_prefix(&[PATTERN]))
            .and_then(|m| m.strip_suffix(&[END]))
            .filter(|m| m.len() == 2 + 2 * VALUES)
            .ok_or("this is not a TD-3 pattern")?;
        if body.iter().any(|half| *half > 15) {
            return Err("the TD-3 pattern is damaged".into());
        }
        let mut values = [0; VALUES];
        for (value, halves) in values.iter_mut().zip(body[2..].chunks(2)) {
            *value = halves[0] << 4 | halves[1];
        }
        Ok(Memory(values))
    }

    pub fn message(&self, slot: Slot) -> Vec<u8> {
        let mut message = [&HEADER[..], &[PATTERN, slot.group, slot.pattern]].concat();
        message.extend(self.0.iter().flat_map(|v| [v >> 4, v & 15]));
        message.push(END);
        message
    }

    /// One bit per step, the first step lowest. Each byte holds steps 1 to 8 or 9 to 16.
    fn mask(&self, at: usize) -> u16 {
        u16::from_le_bytes([self.0[at], self.0[at + 1]])
    }

    fn set_mask(&mut self, at: usize, mask: u16) {
        self.0[at..at + 2].copy_from_slice(&mask.to_le_bytes());
    }

    pub fn pattern(&self) -> Result<(BassPattern, Timing), String> {
        let timing = Timing { steps: self.0[LENGTH] as usize, triplets: self.0[TRIPLETS] != 0 };
        if !(1..=STEPS).contains(&timing.steps) {
            return Err(format!("the pattern has {} steps, 1 to {STEPS} are possible", timing.steps));
        }
        let (notes, rests) = (self.mask(NOTES), self.mask(RESTS));
        let mut pattern = [Step::REST; STEPS];
        // Only steps with a note take an entry from the lists of pitches, accents and slides
        let mut entry = 0;
        for (i, step) in pattern.iter_mut().enumerate() {
            let (note, rest) = (notes >> i & 1 == 1, rests >> i & 1 == 1);
            if rest {
                continue;
            }
            if !note {
                step.gate = Gate::Tie;
                continue;
            }
            let pitch = self.0[PITCHES + entry];
            let upper = pitch & UPPER_C != 0 || pitch & !UPPER_C == 48;
            let above = (pitch & !UPPER_C) as i8 - C as i8 + 12 - if upper { 12 } else { 0 };
            // The flag only makes sense on a C
            if !(0..36).contains(&above) || upper && above % 12 != 0 {
                return Err(format!("step {} has the unknown pitch {pitch:#x}", i + 1));
            }
            *step = Step {
                note: above % 12 + if upper { 12 } else { 0 },
                octave: above / 12 - 1,
                accent: self.0[ACCENTS + entry] != 0,
                slide: self.0[SLIDES + entry] != 0,
                gate: Gate::Note,
            };
            entry += 1;
        }
        Ok((pattern, timing))
    }

    pub fn set_pattern(&mut self, pattern: &BassPattern, timing: Timing) {
        let bits = |f: fn(&Step) -> bool| {
            pattern.iter().enumerate().fold(0, |mask, (i, s)| mask | (f(s) as u16) << i)
        };
        self.set_mask(NOTES, bits(|s| s.gate != Gate::Tie));
        self.set_mask(RESTS, bits(|s| s.gate == Gate::Rest));
        for (entry, step) in pattern.iter().filter(|s| s.is_note()).enumerate() {
            let upper = if step.note == 12 { UPPER_C } else { 0 };
            self.0[PITCHES + entry] = (C as i32 + step.semitone()) as u8 | upper;
            self.0[ACCENTS + entry] = step.accent as u8;
            self.0[SLIDES + entry] = step.slide as u8;
        }
        self.0[TRIPLETS] = timing.triplets as u8;
        self.0[LENGTH] = timing.steps as u8;
    }
}

impl Default for Memory {
    /// Sixteen rests
    fn default() -> Self {
        let mut memory = Memory([0; VALUES]);
        memory.0[PITCHES..ACCENTS].fill(C);
        memory.set_pattern(&[Step::REST; STEPS], Timing::default());
        memory
    }
}

/// A TD-3 on both MIDI ports.
pub struct Device(midi::Dialog);

/// It answers within milliseconds
const PATIENCE: Duration = Duration::from_secs(1);

impl Device {
    pub fn new(ports: midi::Dialog) -> Self {
        Device(ports)
    }

    pub fn read(&mut self, slot: Slot) -> Result<Memory, String> {
        let request = [&HEADER[..], &[REQUEST, slot.group, slot.pattern, END]].concat();
        let place = [&HEADER[..], &[PATTERN, slot.group, slot.pattern]].concat();
        let answer = self.0.ask(&request, |m| m.starts_with(&place), PATIENCE)?;
        Memory::parse(&answer)
    }

    /// Replaces a pattern and reads it back to make sure.
    pub fn write(&mut self, slot: Slot, memory: &Memory) -> Result<(), String> {
        let status = [&HEADER[..], &WRITTEN[..1]].concat();
        let answer = self.0.ask(&memory.message(slot), |m| m.starts_with(&status), PATIENCE)?;
        if answer != [&HEADER[..], &WRITTEN, &[END]].concat() {
            return Err("the TD-3 refused the pattern".into());
        }
        if self.read(slot)? != *memory {
            return Err("the TD-3 holds something else than what was sent".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example of the unofficial documentation: the initial pattern in slot 1A2.
    fn documented() -> Vec<u8> {
        let mut message = vec![0xf0, 0x00, 0x20, 0x32, 0x00, 0x01, 0x0a, 0x78, 0x00, 0x01, 0x00, 0x00];
        message.extend([0x02, 0x04, 0x02, 0x03].repeat(8));
        message.extend([0x00; 32]);
        message.extend([0x00, 0x00]);
        message.extend([0x00, 0x01].repeat(15));
        message.extend([0x00, 0x00, 0x01, 0x00, 0x00, 0x00]);
        message.extend([0x0f, 0x0f, 0x0f, 0x0f, 0x00, 0x00, 0x00, 0x00, 0xf7]);
        message
    }

    fn slot(text: &str) -> Slot {
        text.parse().unwrap()
    }

    #[test]
    fn reads_the_documented_message() {
        let message = documented();
        assert_eq!(message.len(), 123);
        let memory = Memory::parse(&message).unwrap();
        let (pattern, timing) = memory.pattern().unwrap();
        assert_eq!(timing, Timing::default());
        assert!(pattern.iter().all(|s| s.is_note() && !s.accent));
        assert_eq!([pattern[0].semitone(), pattern[1].semitone()], [12, 11]);
        assert!(!pattern[0].slide && pattern[1].slide);
        assert_eq!(memory.message(slot("1a2")), message);
    }

    #[test]
    fn writes_the_documented_rest_masks() {
        // First: a rest on each step. Then: all but the first, and all but the first and last four
        for (played, halves) in [(0, [15, 15, 15, 15]), (1, [15, 14, 15, 15]), (0xf001, [15, 14, 0, 15])] {
            let mut pattern = [Step::REST; STEPS];
            for (i, step) in pattern.iter_mut().enumerate() {
                if played >> i & 1 == 1 {
                    step.gate = Gate::Note;
                }
            }
            let mut memory = Memory::default();
            memory.set_pattern(&pattern, Timing::default());
            assert_eq!(memory.message(slot("1A1"))[118..122], halves);
        }
    }

    #[test]
    fn only_notes_use_up_pitches() {
        let song = rack::Song::default();
        for pattern in song.bass {
            let mut memory = Memory::default();
            memory.set_pattern(&pattern, Timing::default());
            let back = Memory::parse(&memory.message(slot("4B8"))).unwrap().pattern().unwrap().0;
            for (a, b) in pattern.iter().zip(&back) {
                assert_eq!(a.gate, b.gate);
                assert!(!a.is_note() || a == b, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn upper_c_keeps_its_key() {
        let mut memory = Memory::default();
        memory.0[NOTES] = 1;
        memory.0[RESTS] = 0xfe;
        for (value, note, octave) in
            [(0xa4, 12, 0), (0x24, 0, 1), (0xb0, 12, 1), (0x30, 12, 1), (0x98, 12, -1)]
        {
            memory.0[PITCHES] = value;
            let step = memory.pattern().unwrap().0[0];
            assert_eq!((step.note, step.octave), (note, octave), "{value:#x}");
        }
    }

    #[test]
    fn unknown_fields_survive_a_change() {
        let mut memory = Memory::default();
        memory.0[0] = 1;
        memory.0[PITCHES + 15] = 0x1f;
        memory.set_pattern(&[Step { gate: Gate::Note, ..Step::REST }; STEPS], Timing::default());
        assert_eq!(memory.0[0], 1);
    }

    #[test]
    fn length_and_triplets_survive() {
        let timing = Timing { steps: 12, triplets: true };
        let mut memory = Memory::default();
        memory.set_pattern(&rack::Song::default().bass[0], timing);
        let back = Memory::parse(&memory.message(slot("1A1"))).unwrap();
        assert_eq!(back.pattern().unwrap().1, timing);
    }

    #[test]
    fn refuses_what_it_can_not_play() {
        let mut memory = Memory::default();
        for length in [0, 17] {
            memory.0[LENGTH] = length;
            assert!(memory.pattern().is_err());
        }
        assert!(Memory::parse(&documented()[..100]).is_err());
        assert!("5A1".parse::<Slot>().is_err() && "1C1".parse::<Slot>().is_err());
    }
}

/// Talks to a made up device over virtual ports, see the notes in `midi::loopback`.
#[cfg(all(test, unix))]
mod loopback {
    use super::*;
    use midir::os::unix::{VirtualInput, VirtualOutput};
    use midir::{Ignore, MidiInput, MidiOutput};

    #[test]
    #[ignore = "needs a MIDI system"]
    fn reads_and_writes_a_device() {
        let name = format!("clone-test-td3-{}", std::process::id());
        let mut answer = MidiOutput::new("test").unwrap().create_virtual(&name).unwrap();
        let mut memory = Memory::default().message("2B3".parse().unwrap());
        let mut port = MidiInput::new("test").unwrap();
        port.ignore(Ignore::None);
        let hear = move |_: u64, bytes: &[u8], _: &mut ()| {
            if bytes[HEADER.len()] == PATTERN {
                memory = bytes.to_vec();
                answer.send(&[&HEADER[..], &WRITTEN, &[END]].concat()).unwrap();
            } else if bytes[8..10] == memory[8..10] {
                answer.send(&memory).unwrap();
            }
        };
        let _port = port.create_virtual(&name, hear, ()).unwrap();
        std::thread::sleep(Duration::from_millis(300));

        let ports = midi::Settings { input: Some(name.clone()), output: Some(name), ..Default::default() };
        let mut device = Device::new(midi::Dialog::open(&ports).unwrap());
        let slot = "2B3".parse().unwrap();
        let mut memory = device.read(slot).unwrap();
        memory.set_pattern(&rack::Song::default().bass[0], Timing::default());
        device.write(slot, &memory).unwrap();
        assert_eq!(device.read(slot).unwrap(), memory);
        assert!(device.read("1A1".parse().unwrap()).is_err());
    }
}
