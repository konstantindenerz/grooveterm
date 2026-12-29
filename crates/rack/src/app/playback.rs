use super::{App, Mode};
use crate::controls::{CONTROLS, Machine, TEMPO};
use crate::engine::Msg;
use crate::song::*;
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
    /// What another device changed since the last call.
    fn remote(&mut self) -> Option<Remote> {
        None
    }
}

/// Actions of a device that this one follows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Remote {
    Started,
    Stopped,
    /// Beats per minute
    Tempo(i32),
    ClockLost,
    /// The sound card is gone
    SoundLost,
}

#[derive(Clone)]
pub struct Position {
    pub step: [usize; 2],
    pub half_beat: usize,
    pub pattern: [usize; 2],
    pub queued: [Option<usize>; 2],
    pub chain_pos: [usize; 2],
}

/// What the interface knows about the running engine.
#[derive(Default)]
pub struct Playback {
    pub running: bool,
    pub step: [Option<usize>; 2],
    half_beat: usize,
    /// Latest output, for the display
    pub wave: Vec<f32>,
    sound: Option<Box<dyn Sound>>,
    /// The song changed and the engine does not know yet
    unsent: bool,
    /// Patterns the engine would start with
    cued: Option<[usize; 2]>,
    /// Queued patterns the engine has not confirmed yet
    asked: [Option<Option<usize>>; 2],
    now: Duration,
    step_since: [Duration; 2],
}

impl Playback {
    /// Blinks in quarters while running
    pub fn beat(&self) -> bool {
        self.running && self.half_beat.is_multiple_of(2)
    }

    /// Drum step to write to when playing live. True if it is still to come
    pub(super) fn nearest_step(&self, timing: Timing, tempo: i32) -> Option<(usize, bool)> {
        let m = Machine::Drums as usize;
        let step = self.step[m].filter(|_| self.running)?;
        let half = Duration::from_secs_f64(timing.beats() * 30.0 / tempo as f64);
        let ahead = self.now.saturating_sub(self.step_since[m]) > half;
        Some(((step + ahead as usize) % timing.steps, ahead))
    }
}

impl App {
    pub fn connect(&mut self, sound: Box<dyn Sound>) {
        self.playback.sound = Some(sound);
        self.changed();
    }

    /// Call before each frame and before each key. `now` only has to move forward.
    pub fn sync(&mut self, now: Duration) {
        while let Some(remote) = self.playback.sound.as_mut().and_then(|s| s.remote()) {
            self.follow(remote);
        }
        let p = &mut self.playback;
        p.now = now;
        let Some(sound) = &mut p.sound else { return };
        sound.read(&mut p.wave);
        let extra = p.wave.len().saturating_sub(SCOPE_LEN);
        p.wave.drain(..extra);
        if p.unsent && sound.send(Msg::Song(self.song)) {
            p.unsent = false;
        }
        let patterns = self.decks.map(|d| d.pattern);
        if !p.running && p.cued != Some(patterns) && sound.send(Msg::Cue(patterns)) {
            p.cued = Some(patterns);
        }
        let Some(at) = sound.position().filter(|_| p.running) else { return };
        p.half_beat = at.half_beat;
        for (m, step) in at.step.into_iter().enumerate() {
            if p.step[m] != Some(step) {
                p.step[m] = Some(step);
                p.step_since[m] = now;
            }
        }
        for (m, deck) in self.decks.iter_mut().enumerate() {
            deck.pattern = at.pattern[m];
            let queued = at.queued[m];
            // What was asked for last counts until the engine had time to answer
            if p.asked[m].is_none_or(|asked| asked == queued || asked == Some(at.pattern[m])) {
                p.asked[m] = None;
                deck.queued = queued;
            }
            deck.chain_pos = at.chain_pos[m];
        }
        self.keep_cursors_inside();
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

    pub(super) fn queue(&mut self, machine: Machine, pattern: Option<usize>) {
        self.playback.asked[machine as usize] = Some(pattern);
        self.send(Msg::Queue(machine, pattern));
    }

    pub(super) fn run_stop(&mut self) {
        self.playback.running = !self.playback.running;
        if self.playback.running {
            self.send(Msg::Run(self.decks.map(|d| d.pattern)));
            self.message = "Running.".into();
            return;
        }
        self.send(Msg::Stop);
        self.show_stop();
        self.message = "Stopped.".into();
    }

    fn show_stop(&mut self) {
        self.playback.step = [None; 2];
        self.playback.cued = None;
        self.playback.asked = [None; 2];
        for deck in &mut self.decks {
            deck.queued = None;
            deck.chain_pos = 0;
        }
    }

    fn follow(&mut self, remote: Remote) {
        match remote {
            Remote::Started => {
                self.playback.running = true;
                self.message = "Started by MIDI.".into();
            }
            Remote::Stopped => {
                self.playback.running = false;
                self.show_stop();
                self.message = "Stopped by MIDI.".into();
            }
            Remote::Tempo(bpm) => {
                let k = &CONTROLS[TEMPO];
                self.song.knobs[TEMPO] = bpm.clamp(k.min, k.max);
                self.changed();
            }
            Remote::SoundLost => {
                self.message = "The sound device is gone. Start again to hear something.".into()
            }
            Remote::ClockLost => self.message = "MIDI clock is gone, keeping the tempo.".into(),
        }
    }

    pub(super) fn hear_step(&mut self) {
        let step = *self.bass_step();
        if !self.playback.running && step.is_note() {
            let accent = step.accent || self.song.accent_all;
            let deck = self.decks[Machine::Bass as usize];
            self.send(Msg::Hold(self.song.locks[deck.pattern][deck.step]));
            self.send(Msg::Audition { semitone: step.semitone(), accent });
        }
    }

    pub(super) fn strike(&mut self, voice: usize) {
        let deck = self.decks[Machine::Drums as usize];
        self.strike_at(voice, deck.pattern, deck.step, None);
    }

    /// Accented if the step is.
    fn strike_at(&mut self, voice: usize, pattern: usize, step: usize, skip: Option<usize>) {
        if voice > 0 {
            let accent = self.song.drums[pattern][0] >> step & 1 == 1;
            self.send(Msg::Strike { voice, accent, skip });
        }
    }

    /// Drum pattern that plays when the current one ends.
    fn next_drum_pattern(&self) -> usize {
        let deck = self.decks[Machine::Drums as usize];
        if self.song.in_track_mode(Machine::Drums) {
            let chain = self.song.chains[Machine::Drums as usize].as_slice();
            return chain[(deck.chain_pos + 1) % chain.len()] as usize;
        }
        deck.queued.unwrap_or(deck.pattern)
    }

    /// Plays a voice by hand. While running it is also written to the nearest step.
    pub(super) fn tap(&mut self, voice: usize) {
        self.voice = voice;
        let timing = self.timing(Machine::Drums);
        let Some((step, ahead)) = self.playback.nearest_step(timing, self.song.knobs[TEMPO]) else {
            self.strike(voice);
            return;
        };
        let deck = self.decks[Machine::Drums as usize];
        // Just before the end it belongs to the first step of what comes next
        let pattern = if ahead && step == 0 { self.next_drum_pattern() } else { deck.pattern };
        self.save();
        self.song.drums[pattern][voice] |= 1 << step;
        self.decks[Machine::Drums as usize].step = step;
        self.strike_at(voice, pattern, step, ahead.then_some(step));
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
