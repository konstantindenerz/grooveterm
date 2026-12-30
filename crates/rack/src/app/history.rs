use super::App;
use crate::controls::{ACCENT_ALL, Machine};
use crate::song::Song;
use std::collections::VecDeque;

const DEPTH: usize = 200;

/// Undo by keeping whole songs. They are small and plain data.
#[derive(Default)]
pub struct History {
    /// Each with the step of the bassline that was selected
    undo: VecDeque<(Song, usize)>,
    redo: VecDeque<(Song, usize)>,
    /// Controls turned last, two if one is pinned. More turns belong to the same change
    turning: Vec<usize>,
    /// A song was saved and it is not known yet if it will change
    open: bool,
}

impl App {
    /// Call before a change.
    pub(super) fn save(&mut self) {
        let step = self.decks[Machine::Bass as usize].step;
        let h = &mut self.history;
        if h.undo.len() == DEPTH {
            h.undo.pop_front();
        }
        h.undo.push_back((self.song, step));
        h.open = true;
        h.turning.clear();
        self.changed();
    }

    /// Call after each command. A change that changed nothing leaves no trace.
    pub(super) fn settle(&mut self) {
        let h = &mut self.history;
        if !std::mem::take(&mut h.open) {
            return;
        }
        if h.undo.back().is_some_and(|(song, _)| *song == self.song) {
            h.undo.pop_back();
            h.turning.clear();
        } else {
            h.redo.clear();
        }
    }

    /// The next turn is a change of its own, even of the same knob.
    pub(super) fn end_turn(&mut self) {
        self.history.turning.clear();
    }

    pub(super) fn save_turn(&mut self, control: usize) {
        if !self.history.turning.contains(&control) {
            let mut turning = std::mem::take(&mut self.history.turning);
            turning.retain(|other| self.pinned == Some(*other) || self.pinned == Some(control));
            self.save();
            turning.push(control);
            self.history.turning = turning;
        }
        self.changed();
    }

    pub(super) fn step_back(&mut self, forward: bool) {
        let step_entry =
            self.is_writing() && self.machine == Machine::Bass && !self.plays_along(Machine::Bass);
        let deck = self.decks[Machine::Bass as usize];
        let h = &mut self.history;
        let (from, to) = if forward { (&mut h.redo, &mut h.undo) } else { (&mut h.undo, &mut h.redo) };
        let Some((song, step)) = from.pop_back() else {
            self.message = format!("Nothing to {}.", if forward { "redo" } else { "undo" });
            return;
        };
        // Step entry goes on where it was at that moment
        let moves = step_entry && self.song.bass[deck.pattern] != song.bass[deck.pattern];
        to.push_back((self.song, deck.step));
        h.turning.clear();
        self.written = None;
        // Mutes are part of playing, not of editing
        let accents = self.song.knobs[ACCENT_ALL];
        self.song =
            Song { voice_muted: self.song.voice_muted, machine_muted: self.song.machine_muted, ..song };
        self.song.knobs[ACCENT_ALL] = accents;
        if moves {
            self.deck_mut().step = step;
        }
        self.keep_cursors_inside();
        self.message = if forward { "Redone." } else { "Undone." }.into();
        self.changed();
    }
}
