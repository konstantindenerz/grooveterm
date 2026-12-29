use super::App;
use crate::controls::*;
use crate::engine::Msg;
use crate::song::*;

#[derive(Clone, Copy)]
pub enum Clip {
    Bass(BassPattern),
    Drums(DrumPattern),
}

impl App {
    pub(super) fn bass_step(&mut self) -> &mut Step {
        let deck = self.decks[Machine::Bass as usize];
        &mut self.song.bass[deck.pattern][deck.step]
    }

    pub(super) fn drum_pattern(&mut self) -> &mut DrumPattern {
        &mut self.song.drums[self.decks[Machine::Drums as usize].pattern]
    }

    // Controls

    pub(super) fn set_control(&mut self, i: usize, value: i32) {
        self.save_turn(i);
        self.song.knobs[i] = value.clamp(CONTROLS[i].min, CONTROLS[i].max);
    }

    pub(super) fn turn(&mut self, i: usize, by: i32) {
        self.set_control(i, self.song.knobs[i] + by);
        // Stopped, a drum knob plays its voice
        let voice = match i {
            _ if self.playback.running => return,
            BD_LEVEL | BD_TUNE | BD_DECAY => 1,
            SD_LEVEL | SNAPPY => 2,
            TOM_LEVEL => 3,
            TOM_TUNE => 4,
            CYMBAL_LEVEL => 5,
            HAT_LEVEL | HAT_DECAY => 7,
            _ => return,
        };
        self.strike(voice, None);
    }

    pub(super) fn accent_all(&mut self) {
        self.song.accent_all = !self.song.accent_all;
        let what = if self.song.accent_all { "every note is accented" } else { "accents follow the pattern" };
        self.message = format!("Bassline: {what}.");
        self.changed();
    }

    // Steps

    pub(super) fn move_step(&mut self, by: i32) {
        self.deck_mut().step = (self.deck().step as i32 + by).rem_euclid(STEPS as i32) as usize;
    }

    pub(super) fn pick_step(&mut self, step: usize) {
        self.focus(Section::Steps);
        self.deck_mut().step = step;
    }

    /// Changes the note under the cursor, if there is one.
    pub(super) fn edit_note(&mut self, change: impl Fn(&mut Step)) {
        if !self.bass_step().is_note() {
            self.message = "No note on this step.".into();
            return;
        }
        self.save();
        change(self.bass_step());
        self.hear_step();
    }

    pub(super) fn shift_pitch(&mut self, by: i32) {
        self.save();
        let step = self.bass_step();
        if step.is_note() {
            step.note = (step.note + by as i8).clamp(0, 12);
        } else {
            step.gate = Gate::Note;
        }
        self.hear_step();
    }

    pub(super) fn write_note(&mut self, note: i8) {
        self.focus(Section::Steps);
        self.save();
        let step = self.bass_step();
        step.note = note;
        step.gate = Gate::Note;
        self.hear_step();
        if self.is_writing() {
            self.move_step(1);
        }
    }

    pub(super) fn set_gate(&mut self, gate: Gate) {
        self.focus(Section::Steps);
        self.save();
        self.bass_step().gate = gate;
        self.hear_step();
    }

    // Drum voices

    pub(super) fn flip(&mut self, voice: usize) {
        self.save();
        let bit = 1 << self.decks[Machine::Drums as usize].step;
        let row = &mut self.drum_pattern()[voice];
        *row ^= bit;
        if *row & bit != 0 && !self.playback.running {
            self.strike(voice, None);
        }
    }

    /// Every fourth step, every second, all, none
    pub(super) fn fill_voice(&mut self) {
        const FILLS: [u16; 4] = [0x1111, 0x5555, 0xffff, 0];
        self.save();
        let voice = self.voice;
        let row = &mut self.drum_pattern()[voice];
        let next = FILLS.iter().position(|f| f == row).map_or(0, |i| (i + 1) % FILLS.len());
        *row = FILLS[next];
    }

    pub(super) fn mute_voice(&mut self) {
        let muted = &mut self.song.voice_muted[self.voice];
        *muted = !*muted;
        self.message = format!("{} {}.", VOICES[self.voice].1, if *muted { "muted" } else { "back in" });
        self.changed();
    }

    // Patterns

    pub(super) fn load(&mut self, slot: usize) {
        self.deck_mut().slot = slot;
        if !self.playback.running {
            self.deck_mut().pattern = slot;
            self.message = format!("Pattern {} loaded.", slot + 1);
        } else if self.song.in_track_mode(self.machine) {
            self.message = "The track picks the patterns while it runs.".into();
        } else {
            let queued = (slot != self.deck().pattern).then_some(slot);
            self.deck_mut().queued = queued;
            if queued.is_some() {
                self.message = format!("Pattern {} starts at the end of the bar.", slot + 1);
            }
            self.send(Msg::Queue(self.machine, queued));
        }
    }

    pub(super) fn copy(&mut self) {
        let slot = self.deck().slot;
        self.clip = Some(match self.machine {
            Machine::Bass => Clip::Bass(self.song.bass[slot]),
            Machine::Drums => Clip::Drums(self.song.drums[slot]),
        });
        self.message = format!("Pattern {} copied.", slot + 1);
    }

    pub(super) fn paste(&mut self) {
        let slot = self.deck().slot;
        match (self.clip, self.machine) {
            (Some(Clip::Bass(p)), Machine::Bass) => {
                self.save();
                self.song.bass[slot] = p;
            }
            (Some(Clip::Drums(p)), Machine::Drums) => {
                self.save();
                self.song.drums[slot] = p;
            }
            (clip, _) => {
                let why = if clip.is_some() {
                    "That pattern belongs to the other machine."
                } else {
                    "Nothing copied yet."
                };
                self.message = why.into();
                return;
            }
        }
        self.message = format!("Pasted into pattern {}.", slot + 1);
    }

    // Track

    pub(super) fn change_link(&mut self, by: i32) {
        self.save();
        let link = self.deck().link;
        let slot = &mut self.song.chains[self.machine as usize].slots[link];
        *slot = (*slot as i32 + by).rem_euclid(PATTERNS as i32) as u8;
    }

    pub(super) fn insert_link(&mut self) {
        self.save();
        let link = self.deck().link;
        let chain = &mut self.song.chains[self.machine as usize];
        chain.insert(link);
        let last = chain.len - 1;
        self.deck_mut().link = (link + 1).min(last);
    }

    pub(super) fn remove_link(&mut self) {
        self.save();
        let link = self.deck().link;
        let chain = &mut self.song.chains[self.machine as usize];
        chain.remove(link);
        let last = chain.len - 1;
        self.deck_mut().link = link.min(last);
    }
}
