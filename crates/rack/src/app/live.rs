//! What a player reaches for without looking: drum mutes, a second knob, the machine behind,
//! and which pattern is in view.

use super::{App, Mode};
use crate::controls::{CONTROLS, Machine, Section};
use crate::song::{BD, PATTERNS};

impl App {
    pub(super) fn end_mute(&mut self) {
        if let Mode::Mute { writing } = self.mode {
            self.mode = if writing { Mode::Write } else { Mode::Normal };
        }
    }

    pub(super) fn pin(&mut self, control: usize) {
        let name = CONTROLS[control].name;
        self.pinned = if self.pinned == Some(control) { None } else { Some(control) };
        self.message = match self.pinned {
            Some(_) => format!("[ ] turns {name}."),
            None => format!("{name} is no longer pinned."),
        };
    }

    pub(super) fn turn_pinned(&mut self, by: i32) {
        match self.pinned {
            Some(control) => self.turn(control, by),
            None => self.message = "Nothing pinned. P pins the selected knob.".into(),
        }
    }

    /// Counts on from the pattern that is waiting, so two presses go two patterns on.
    pub(super) fn queue_other(&mut self, by: i32) {
        let machine = self.machine.other();
        let deck = self.decks[machine as usize];
        let from = deck.queued.unwrap_or(self.sounding(machine)) as i32;
        self.load(machine, (from + by).rem_euclid(PATTERNS as i32) as usize);
    }

    /// The pattern a machine plays, or starts with. Not always the one in view.
    pub fn sounding(&self, machine: Machine) -> usize {
        let deck = &self.decks[machine as usize];
        if self.playback.running { deck.playing } else { deck.pattern }
    }

    /// The step that sounds, if the pattern in view has it.
    pub fn playhead(&self, machine: Machine) -> Option<usize> {
        let shown = self.decks[machine as usize].pattern == self.sounding(machine);
        self.playback.step[machine as usize].filter(|_| shown)
    }

    /// The step that plays has an audible bass drum.
    pub fn kicks(&self) -> bool {
        let song = &self.song;
        let silent = song.machine_muted[Machine::Drums as usize] || song.voice_muted[BD];
        let line = song.drums[self.sounding(Machine::Drums)][BD];
        !silent
            && self.playback.running
            && self.playback.step[Machine::Drums as usize].is_some_and(|i| line >> i & 1 == 1)
    }

    /// The letters and lock turns go to the step that plays instead of the cursor.
    pub fn plays_along(&self, machine: Machine) -> bool {
        self.playback.running && !self.decks[machine as usize].held
    }

    pub(super) fn toggle_follow(&mut self) {
        if !self.playback.running {
            self.message = "Nothing plays, so there is nothing to follow.".into();
            return;
        }
        if self.deck().held {
            let playing = self.sounding(self.machine);
            self.show(playing, false);
            self.message = format!("Follows what plays, now pattern {}.", playing + 1);
        } else {
            let shown = self.deck().pattern;
            self.show(shown, true);
            self.message = format!("Pattern {} stays in view. F follows again.", shown + 1);
        }
    }

    /// Opens the pattern under the cursor. What plays goes on.
    pub(super) fn edit_slot(&mut self) {
        let slot = self.deck().slot;
        if self.playback.running {
            self.show(slot, true);
            let playing = self.sounding(self.machine) + 1;
            self.message = format!("Pattern {} in view, {playing} plays. F follows again.", slot + 1);
        } else {
            self.load(self.machine, slot);
        }
        self.focus(Section::Steps);
    }

    fn show(&mut self, pattern: usize, held: bool) {
        self.end_turn();
        self.recorded = None;
        self.written = None;
        let deck = self.deck_mut();
        deck.pattern = pattern;
        deck.held = held;
        self.keep_cursors_inside();
    }
}
