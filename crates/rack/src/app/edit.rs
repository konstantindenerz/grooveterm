use super::App;
use crate::controls::*;
use crate::song::*;

// There is only ever one
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy)]
pub enum Clip {
    Bass(BassPattern, [Locks; STEPS], Timing),
    Drums(DrumPattern, Timing),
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
        if self.records(i) {
            self.set_lock(i, value);
            return;
        }
        // Like the mutes it is part of playing, so there is nothing to undo
        if i == ACCENT_ALL {
            self.changed();
        } else {
            self.save_turn(i);
        }
        self.song.knobs[i] = value.clamp(CONTROLS[i].min, CONTROLS[i].max);
    }

    pub(super) fn turn(&mut self, i: usize, by: i32) {
        self.set_control(i, self.turned_from(i) + by);
        // Stopped, a drum knob plays its voice
        let voice = match i {
            _ if self.playback.running => return,
            BD_LEVEL | BD_TUNE | BD_DECAY => BD,
            SD_LEVEL | SNAPPY => SD,
            TOM_LEVEL => LT,
            TOM_TUNE => HT,
            CYMBAL_LEVEL => CY,
            HAT_LEVEL | HAT_DECAY => OH,
            _ => return,
        };
        self.strike(voice);
    }

    pub(super) fn accent_all(&mut self) {
        self.song.knobs[ACCENT_ALL] ^= 1;
        let what =
            if self.song.accents_all() { "every note is accented" } else { "accents follow the pattern" };
        self.message = format!("Bassline: {what}.");
        self.changed();
    }

    // Steps

    pub(super) fn move_step(&mut self, by: i32) {
        self.end_turn();
        self.written = None;
        self.deck_mut().step =
            (self.deck().step as i32 + by).rem_euclid(self.timing(self.machine).steps as i32) as usize;
    }

    pub(super) fn pick_step(&mut self, step: usize) {
        self.end_turn();
        self.written = None;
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

    /// Walks through the octaves. Only the highest note of all needs the high C key.
    pub(super) fn shift_pitch(&mut self, by: i32) {
        self.save();
        let step = self.bass_step();
        if step.is_note() {
            let semitone = (step.semitone() + by).clamp(-12, 24);
            let octave = semitone.div_euclid(12).min(1);
            (step.note, step.octave) = ((semitone - octave * 12) as i8, octave as i8);
        } else {
            step.gate = Gate::Note;
        }
        self.hear_step();
    }

    /// A new note is plain. Only a click on the keyboard changes the pitch of one that is there.
    pub(super) fn write_note(&mut self, note: i8) {
        self.focus(Section::Steps);
        let new = Step { note, gate: Gate::Note, ..Step::REST };
        if self.is_writing() {
            if !self.record_step(new) {
                self.write_step(new);
            }
            return;
        }
        self.save();
        let step = self.bass_step();
        *step = if step.is_note() { Step { note, ..*step } } else { new };
        self.hear_step();
    }

    pub(super) fn write_rest(&mut self) {
        if !self.record_step(Step::REST) {
            self.write_step(Step::REST);
        }
    }

    /// Step entry: writes at the cursor and moves on.
    fn write_step(&mut self, new: Step) {
        self.save();
        *self.bass_step() = new;
        self.hear_step();
        let deck = self.decks[Machine::Bass as usize];
        self.move_step(1);
        self.written = Some((deck.pattern, deck.step));
    }

    /// Changes what the letters wrote last, or the note under the cursor if that moved since.
    pub(super) fn edit_written(&mut self, change: impl Fn(&mut Step)) {
        let deck = self.decks[Machine::Bass as usize];
        let (pattern, i) = self.written.unwrap_or((deck.pattern, deck.step));
        if !self.song.bass[pattern][i].is_note() {
            self.message = format!("No note on step {}.", i + 1);
            return;
        }
        self.save();
        let step = &mut self.song.bass[pattern][i];
        change(step);
        let signs = [
            (step.octave > 0, "octave up"),
            (step.octave < 0, "octave down"),
            (step.accent, "accent"),
            (step.slide, "slide"),
        ];
        let signs: Vec<_> = signs.into_iter().filter(|(on, _)| *on).map(|(_, name)| name).collect();
        let signs = if signs.is_empty() { "plain".into() } else { signs.join(", ") };
        self.message = format!("Step {}: {signs}.", i + 1);
        self.hear(pattern, i);
    }

    /// Only a note has octave, accent and slide. Otherwise they would come back with the next one.
    pub(super) fn set_gate(&mut self, gate: Gate) {
        self.focus(Section::Steps);
        self.save();
        let step = self.bass_step();
        *step = match gate {
            Gate::Note => Step { gate, ..*step },
            _ => Step { gate, note: step.note, ..Step::REST },
        };
        self.hear_step();
    }

    // Drum voices

    pub(super) fn flip(&mut self, voice: usize) {
        self.save();
        let bit = 1 << self.decks[Machine::Drums as usize].step;
        let row = &mut self.drum_pattern()[voice];
        *row ^= bit;
        if *row & bit != 0 && !self.playback.running {
            self.strike(voice);
        }
    }

    pub(super) fn clear_hit(&mut self) {
        self.save();
        let bit = 1 << self.decks[Machine::Drums as usize].step;
        let voice = self.voice;
        self.drum_pattern()[voice] &= !bit;
    }

    pub(super) fn clear_voice(&mut self) {
        self.save();
        let voice = self.voice;
        if std::mem::take(&mut self.drum_pattern()[voice]) != 0 {
            self.message = format!("{} cleared. z undoes it.", VOICES[voice].1);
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

    pub(super) fn mute_voice(&mut self, voice: usize) {
        let muted = &mut self.song.voice_muted[voice];
        *muted = !*muted;
        self.message = format!("{} {}.", VOICES[voice].1, if *muted { "muted" } else { "back in" });
        self.changed();
    }

    // Patterns

    /// Changes the pattern of a machine, at the end of the current one while it runs.
    pub(super) fn load(&mut self, machine: Machine, slot: usize) {
        self.end_turn();
        self.written = None;
        let track_mode = self.song.in_track_mode(machine);
        let deck = &mut self.decks[machine as usize];
        deck.slot = slot;
        if !self.playback.running {
            deck.pattern = slot;
            self.keep_cursors_inside();
            let first = self.song.chains[machine as usize].slots[0] + 1;
            let then = if track_mode { format!(" The track starts with {first}.") } else { String::new() };
            self.message = format!("{}: pattern {} loaded.{then}", machine.name(), slot + 1);
        } else if track_mode {
            self.message = format!("{}: the track picks the patterns while it runs.", machine.name());
        } else {
            let queued = (slot != deck.playing).then_some(slot);
            deck.queued = queued;
            self.message = match queued {
                Some(_) => super::playback::waits(machine, slot),
                None => format!("{}: stays on pattern {}.", machine.name(), slot + 1),
            };
            self.announced = queued.map(|slot| (machine, slot));
            self.queue(machine, queued);
        }
    }

    /// Takes the notes and the locks. Length and scale stay.
    pub(super) fn clear(&mut self, slot: usize) {
        self.save();
        match self.machine {
            Machine::Bass => {
                self.song.bass[slot] = [Step::REST; STEPS];
                self.song.locks[slot] = Default::default();
            }
            Machine::Drums => self.song.drums[slot] = Default::default(),
        }
        self.message = format!("Pattern {} cleared. z undoes it.", slot + 1);
    }

    pub(super) fn copy(&mut self) {
        let slot = self.deck().slot;
        self.clip = Some(match self.machine {
            Machine::Bass => {
                Clip::Bass(self.song.bass[slot], self.song.locks[slot], self.song.timing[0][slot])
            }
            Machine::Drums => Clip::Drums(self.song.drums[slot], self.song.timing[1][slot]),
        });
        self.message = format!("Pattern {} copied.", slot + 1);
    }

    pub(super) fn paste(&mut self) {
        let slot = self.deck().slot;
        match (self.clip, self.machine) {
            (Some(Clip::Bass(p, locks, timing)), Machine::Bass) => {
                self.save();
                self.song.bass[slot] = p;
                self.song.locks[slot] = locks;
                self.song.timing[0][slot] = timing;
            }
            (Some(Clip::Drums(p, timing)), Machine::Drums) => {
                self.save();
                self.song.drums[slot] = p;
                self.song.timing[1][slot] = timing;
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
        self.keep_cursors_inside();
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
