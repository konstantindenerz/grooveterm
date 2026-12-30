//! Length and scale of the patterns, and knob positions held by single steps.

use super::{App, Mode};
use crate::controls::*;
use crate::song::*;

impl App {
    /// Length and scale of the pattern in view.
    pub fn timing(&self, machine: Machine) -> Timing {
        self.song.timing[machine as usize][self.decks[machine as usize].pattern]
    }

    fn timing_mut(&mut self) -> &mut Timing {
        let pattern = self.deck().pattern;
        &mut self.song.timing[self.machine as usize][pattern]
    }

    pub(super) fn change_length(&mut self, by: i32) {
        self.save();
        let timing = self.timing_mut();
        timing.steps = (timing.steps as i32 + by).clamp(1, STEPS as i32) as usize;
        let steps = timing.steps;
        self.message = format!("Last step is {steps}.{}", self.drift());
        self.keep_cursors_inside();
    }

    pub(super) fn toggle_triplets(&mut self) {
        self.save();
        let timing = self.timing_mut();
        timing.triplets = !timing.triplets;
        let scale = if timing.triplets { "Three" } else { "Four" };
        self.message = format!("{scale} steps to the beat.{}", self.drift());
    }

    /// Hint for a pattern that does not end with the bar, so it moves against the other machine.
    fn drift(&self) -> &'static str {
        let timing = self.timing(self.machine);
        let bar = if timing.triplets { 12 } else { 16 };
        match (bar % timing.steps == 0, timing.triplets) {
            (true, _) => "",
            (_, true) => " Drifts, 12 steps fill a bar. R realigns.",
            (_, false) => " Drifts against the bar. R realigns.",
        }
    }

    /// Pattern and step whose locks count at the moment: what sounds, or what is being edited.
    fn locked_step(&self) -> Option<(usize, usize)> {
        let deck = self.decks[0];
        let cursor = self.is_writing() || self.section() == Section::Steps;
        if self.machine == Machine::Bass && cursor && !self.plays_along(Machine::Bass) {
            return Some((deck.pattern, deck.step));
        }
        self.playback.step[0].map(|step| (self.sounding(Machine::Bass), step))
    }

    pub fn locks(&self, step: usize) -> Locks {
        self.song.locks[self.decks[0].pattern][step]
    }

    /// Where a knob stands, including the locks.
    pub fn knob(&self, control: usize) -> i32 {
        let lock = self.locked_step().and_then(|(pattern, step)| self.song.locks[pattern][step].get(control));
        lock.unwrap_or(self.song.knobs[control])
    }

    /// In write mode the turns of these knobs belong to a step.
    pub fn records(&self, control: usize) -> bool {
        self.mode == Mode::Write && self.machine == Machine::Bass && LOCKABLE.contains(&control)
    }

    /// Value a turn starts from. While running, a sweep goes on over the steps it passes.
    pub(super) fn turned_from(&self, control: usize) -> i32 {
        match self.recorded {
            Some((c, value)) if c == control && self.records(control) => value,
            _ if self.records(control) => self.knob(control),
            _ => self.song.knobs[control],
        }
    }

    pub(super) fn set_lock(&mut self, control: usize, value: i32) {
        let Some((pattern, step)) = self.locked_step() else { return };
        let k = &CONTROLS[control];
        let value = value.clamp(k.min, k.max);
        // One undo step for a sweep, apart from turning the knob itself
        self.save_turn(CONTROLS.len() + control);
        self.song.locks[pattern][step].set(control, value);
        self.recorded = self.plays_along(Machine::Bass).then_some((control, value));
    }

    pub(super) fn next_lock(&mut self, by: i32) {
        let at = LOCKABLE.iter().position(|c| *c == self.lock_knob).unwrap_or(0) as i32;
        self.lock_knob = LOCKABLE[(at + by).rem_euclid(LOCKABLE.len() as i32) as usize];
        self.recorded = None;
    }

    pub(super) fn clear_locks(&mut self) {
        let step = self.decks[0].step;
        if self.locks(step).is_empty() {
            self.message = "No locks on this step.".into();
            return;
        }
        self.save();
        self.song.locks[self.decks[0].pattern][step] = Locks::default();
        self.message = format!("Locks of step {} cleared.", step + 1);
    }

    pub(super) fn clear_all_locks(&mut self) {
        self.save();
        self.song.locks[self.decks[0].pattern] = Default::default();
        self.message = "All locks of the pattern cleared.".into();
    }
}
