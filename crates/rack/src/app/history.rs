use super::App;
use crate::song::Song;
use std::collections::VecDeque;

const DEPTH: usize = 200;

/// Undo by keeping whole songs. They are small and plain data.
#[derive(Default)]
pub struct History {
    undo: VecDeque<Song>,
    redo: VecDeque<Song>,
    /// Controls turned last, two if one is pinned. More turns belong to the same change
    turning: Vec<usize>,
}

impl App {
    /// Call before a change.
    pub(super) fn save(&mut self) {
        let h = &mut self.history;
        if h.undo.len() == DEPTH {
            h.undo.pop_front();
        }
        h.undo.push_back(self.song);
        h.redo.clear();
        h.turning.clear();
        self.changed();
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
        let h = &mut self.history;
        let (from, to) = if forward { (&mut h.redo, &mut h.undo) } else { (&mut h.undo, &mut h.redo) };
        let Some(song) = from.pop_back() else {
            self.message = format!("Nothing to {}.", if forward { "redo" } else { "undo" });
            return;
        };
        to.push_back(self.song);
        h.turning.clear();
        // Mutes are part of playing, not of editing
        self.song = Song {
            voice_muted: self.song.voice_muted,
            machine_muted: self.song.machine_muted,
            accent_all: self.song.accent_all,
            ..song
        };
        for (deck, chain) in self.decks.iter_mut().zip(&self.song.chains) {
            deck.link = deck.link.min(chain.len - 1);
        }
        self.message = if forward { "Redone." } else { "Undone." }.into();
        self.changed();
    }
}
