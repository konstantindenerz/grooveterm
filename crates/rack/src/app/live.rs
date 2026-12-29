//! What a player reaches for without looking: drum mutes, a second knob, the machine behind.

use super::{App, Mode};
use crate::controls::CONTROLS;
use crate::song::PATTERNS;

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
        let from = deck.queued.unwrap_or(deck.pattern) as i32;
        self.load(machine, (from + by).rem_euclid(PATTERNS as i32) as usize);
    }
}
