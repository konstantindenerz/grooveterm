use super::App;
use crate::controls::Machine;
use crate::song::*;

impl App {
    pub(super) fn randomise(&mut self, slot: usize) {
        self.save();
        match self.machine {
            Machine::Bass => {
                self.song.bass[slot] = self.random_line();
                self.song.locks[slot] = Default::default();
            }
            Machine::Drums => self.song.drums[slot] = self.random_beat(),
        }
        self.message = format!("Pattern {} randomised. z undoes it.", slot + 1);
    }

    fn pick(&mut self, n: usize) -> usize {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        (self.random >> 8) as usize % n
    }

    /// True in `percent` of the calls.
    fn chance(&mut self, percent: usize) -> bool {
        self.pick(100) < percent
    }

    /// Mostly the root, the rest from the minor pentatonic scale.
    fn random_line(&mut self) -> BassPattern {
        const NOTES: [i8; 9] = [0, 0, 0, 0, 3, 5, 7, 10, 12];
        let line = std::array::from_fn(|i| Step {
            note: if i == 0 { 0 } else { NOTES[self.pick(NOTES.len())] },
            octave: match self.pick(100) {
                0..16 => 1,
                16..32 => -1,
                _ => 0,
            },
            accent: self.chance(28),
            slide: self.chance(24),
            gate: match self.pick(100) {
                0..16 if i > 0 => Gate::Rest,
                16..21 if i > 0 => Gate::Tie,
                _ => Gate::Note,
            },
        });
        line.map(|s: Step| if s.is_note() { s } else { Step { gate: s.gate, ..Step::REST } })
    }

    fn random_beat(&mut self) -> DrumPattern {
        // One digit per step, 9 always plays
        let bass = if self.chance(60) { "9001900190019012" } else { "9002003080300200" };
        let clap = if self.chance(40) { "0000900000009000" } else { "" };
        let mut beat = [
            "2020202020202020",
            bass,
            "0000900100009002",
            "0000001000100010",
            "0000000100010100",
            "1000000000000000",
            clap,
            "0080008000800080",
            "8282828282828284",
        ]
        .map(|odds| {
            odds.bytes().enumerate().fold(0, |row, (i, c)| {
                let odds = (c - b'0') as usize * 100 / 9;
                row | (self.chance(odds) as u16) << i
            })
        });
        // On the same step the closed hat would cut the open one short
        beat[CH] &= !beat[OH];
        beat
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_hats_are_not_cut_by_accident() {
        let mut app = App::new(Song::default(), 1);
        let mut beats = app.song.drums.to_vec();
        beats.extend((0..50).map(|_| app.random_beat()));
        assert!(beats.iter().all(|beat| beat[CH] & beat[OH] == 0));
    }
}
