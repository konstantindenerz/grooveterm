use super::{App, Mode};
use crate::controls::{Machine, TEMPO};
use crate::engine::Msg;
use crate::song::STEPS;
use std::time::Duration;

const SCOPE_LEN: usize = 2048;

/// Where the engine runs. The terminal program puts a sound card behind it.
pub trait Sound {
    /// False if the message has to be sent again.
    fn send(&mut self, msg: Msg) -> bool;
    /// `None` while stopped.
    fn position(&self) -> Option<Position>;
    /// Appends what was played since the last call.
    fn read(&mut self, into: &mut Vec<f32>);
}

#[derive(Clone)]
pub struct Position {
    pub step: usize,
    pub pattern: [usize; 2],
    pub queued: [Option<usize>; 2],
    pub chain_pos: [usize; 2],
}

/// What the interface knows about the running engine.
#[derive(Default)]
pub struct Playback {
    pub running: bool,
    pub step: Option<usize>,
    /// Latest output, for the display
    pub wave: Vec<f32>,
    sound: Option<Box<dyn Sound>>,
    /// The song changed and the engine does not know yet
    unsent: bool,
    now: Duration,
    step_since: Duration,
}

impl Playback {
    /// Blinks in quarters while running
    pub fn beat(&self) -> bool {
        self.running && self.step.is_none_or(|s| s % 4 < 2)
    }

    /// Step to write to when playing live. True if it is still to come
    pub(super) fn nearest_step(&self, tempo: i32) -> Option<(usize, bool)> {
        let step = self.step.filter(|_| self.running)?;
        let half = Duration::from_secs_f64(7.5 / tempo as f64);
        let ahead = self.now.saturating_sub(self.step_since) > half;
        Some(((step + ahead as usize) % STEPS, ahead))
    }
}

impl App {
    pub fn connect(&mut self, sound: Box<dyn Sound>) {
        self.playback.sound = Some(sound);
        self.changed();
    }

    /// Call before each frame and before each key. `now` only has to move forward.
    pub fn sync(&mut self, now: Duration) {
        let p = &mut self.playback;
        p.now = now;
        let Some(sound) = &mut p.sound else { return };
        sound.read(&mut p.wave);
        let extra = p.wave.len().saturating_sub(SCOPE_LEN);
        p.wave.drain(..extra);
        if p.unsent && sound.send(Msg::Song(self.song)) {
            p.unsent = false;
        }
        let Some(at) = sound.position().filter(|_| p.running) else { return };
        if p.step != Some(at.step) {
            p.step = Some(at.step);
            p.step_since = now;
        }
        for (m, deck) in self.decks.iter_mut().enumerate() {
            deck.pattern = at.pattern[m];
            deck.queued = at.queued[m];
            deck.chain_pos = at.chain_pos[m];
        }
    }

    pub(super) fn changed(&mut self) {
        self.playback.unsent = true;
    }

    /// Sends the song first if it changed, so the message meets the state on screen.
    pub(super) fn send(&mut self, msg: Msg) {
        let p = &mut self.playback;
        if let Some(sound) = &mut p.sound {
            if p.unsent {
                p.unsent = !sound.send(Msg::Song(self.song));
            }
            sound.send(msg);
        }
    }

    pub(super) fn run_stop(&mut self) {
        self.playback.running = !self.playback.running;
        if self.playback.running {
            self.send(Msg::Run(self.decks.map(|d| d.pattern)));
            self.message = "Running.".into();
            return;
        }
        self.send(Msg::Stop);
        self.playback.step = None;
        for deck in &mut self.decks {
            deck.queued = None;
            deck.chain_pos = 0;
        }
        self.message = "Stopped.".into();
    }

    pub(super) fn hear_step(&mut self) {
        let step = *self.bass_step();
        if !self.playback.running && step.is_note() {
            let accent = step.accent || self.song.accent_all;
            self.send(Msg::Audition { semitone: step.semitone(), accent });
        }
    }

    pub(super) fn strike(&mut self, voice: usize, skip: Option<usize>) {
        if voice > 0 {
            let step = self.decks[Machine::Drums as usize].step;
            let accent = self.drum_pattern()[0] >> step & 1 == 1;
            self.send(Msg::Strike { voice, accent, skip });
        }
    }

    /// Plays a voice by hand. While running it is also written to the nearest step.
    pub(super) fn tap(&mut self, voice: usize) {
        self.voice = voice;
        let mut skip = None;
        if let Some((step, ahead)) = self.playback.nearest_step(self.song.knobs[TEMPO]) {
            skip = ahead.then_some(step);
            self.save();
            self.drum_pattern()[voice] |= 1 << step;
            self.decks[Machine::Drums as usize].step = step;
        }
        self.strike(voice, skip);
    }

    /// Mutes the machine in the background. If the one in front is silent, it comes back first.
    pub(super) fn mute_other(&mut self) {
        let silent = self.song.machine_muted[self.machine as usize];
        let target = if silent { self.machine } else { self.machine.other() };
        let muted = &mut self.song.machine_muted[target as usize];
        *muted = !*muted;
        self.message = format!("{} {}.", target.name(), if *muted { "muted" } else { "back in" });
        self.changed();
    }

    pub fn is_writing(&self) -> bool {
        self.mode == Mode::Write
    }
}
