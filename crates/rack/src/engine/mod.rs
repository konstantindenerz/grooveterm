//! Sequencer and mixer. Runs inside the audio callback, so nothing here allocates or locks.

mod bass;
mod drums;
mod sync;

use crate::controls::{Machine, SHUFFLE, TEMPO, TUNE};
use crate::song::{Gate, Locks, Song, Timing};
use bass::Bass;
pub use bass::from_first_curves;
use drums::Drums;
pub use drums::kick_shape;
pub use sync::Event;
use sync::{Follower, Outbox};

// Boxing the song would mean freeing memory on the audio thread
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy)]
pub enum Msg {
    Song(Song),
    /// Start with these patterns
    Run([usize; 2]),
    Stop,
    /// Patterns to use if the start comes from outside
    Cue([usize; 2]),
    /// Start with the next pulse of the outside clock, or go on from where it stopped
    Arm {
        from_start: bool,
    },
    /// Change the pattern of a machine when its current one ends. `None` takes it back
    Queue(Machine, Option<usize>),
    /// Start both machines over at the next bar, counted from the start
    Realign,
    Audition {
        semitone: i32,
        accent: bool,
    },
    /// The note just auditioned was recorded on this step, which is still to come
    Played(usize),
    /// Knob positions for the notes auditioned from now on
    Hold(Locks),
    /// Hold a note played on another device. Unlike the ones below this and the next two are not
    /// reported back. With `slide` it glides from the one before
    Play {
        semitone: i32,
        accent: bool,
        slide: bool,
    },
    Release,
    Hit {
        voice: usize,
        accent: bool,
    },
    /// Play a drum by hand. `skip` is a step that was just recorded and is still to come
    Strike {
        voice: usize,
        accent: bool,
        skip: Option<usize>,
    },
}

/// Keeps kick and accents at the start values below the knee most of the time
const HEADROOM: f64 = 0.75;
/// In beats, far less than a sample
const ROUNDING: f64 = 1e-7;
/// Beats of a bar
const BAR: f64 = 4.0;
/// How much of its step a note lasts that is not held
const NOTE_LENGTH: f64 = 0.55;
/// Share of the way to muted or back that one sample covers at 48 kHz
const FADE: f64 = 0.004;

/// What keeps the gate of the bassline open.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sounding {
    Nothing,
    /// A step that started at this beat
    Step(f64),
    /// A note auditioned for this many more samples
    Audition(f64),
    /// A key on another device
    Key,
}

pub struct Engine {
    rate: f64,
    song: Song,
    bass: Bass,
    drums: Drums,
    running: bool,
    /// Quarters since the start. Both machines follow it, so they stay together at any tempo
    pub beat: f64,
    /// Step that sounds right now
    pub step: [Option<usize>; 2],
    pub pattern: [usize; 2],
    pub queued: [Option<usize>; 2],
    pub chain_pos: [usize; 2],
    next: [usize; 2],
    /// Beat of the next step before shuffle
    due: [f64; 2],
    /// Beat at which both start over
    bar: Option<f64>,
    locks: Locks,
    sounding: Sounding,
    /// The latest note slides on, also after ties
    glides: bool,
    /// The note lasts until the next step
    held: bool,
    skip: Option<(usize, usize)>,
    /// Bassline step that already sounds
    played: Option<usize>,
    gain: [f64; 2],
    /// `FADE` at the rate of this engine, so a mute takes as long at any
    fade: f64,
    /// MIDI clock pulses sent since the start, 24 to the beat
    pulses: u32,
    outside: Follower,
    /// Waits for a pulse. True starts from the top
    armed: Option<bool>,
    outbox: Outbox,
}

impl Engine {
    pub fn new(rate: f64, song: Song) -> Self {
        let mut e = Engine {
            rate,
            song,
            bass: Bass::new(rate),
            drums: Drums::new(rate),
            running: false,
            beat: 0.0,
            step: [None; 2],
            pattern: [0; 2],
            queued: [None; 2],
            chain_pos: [0; 2],
            next: [0; 2],
            due: [0.0; 2],
            bar: None,
            locks: Locks::default(),
            sounding: Sounding::Nothing,
            glides: false,
            held: false,
            skip: None,
            played: None,
            gain: song.machine_muted.map(|muted| !muted as u8 as f64),
            fade: -((-FADE).ln_1p() * 48000.0 / rate).exp_m1(),
            pulses: 0,
            outside: Follower::new(rate),
            armed: None,
            outbox: Outbox::new(),
        };
        e.set_song(song);
        e
    }

    fn set_song(&mut self, song: Song) {
        self.song = song;
        // A song that arrives in the middle of a step may have changed its locks
        if let Some(step) = self.step[0] {
            self.locks = song.locks[self.pattern[0]][step];
        }
        self.bass.set(&self.locks.apply(song.knobs));
        self.drums.set(&self.song.knobs);
        self.look_ahead();
    }

    fn lock(&mut self, locks: Locks) {
        if locks != self.locks {
            self.locks = locks;
            self.bass.set(&locks.apply(self.song.knobs));
        }
    }

    pub fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Song(song) => self.set_song(song),
            Msg::Run(pattern) => {
                self.pattern = pattern;
                self.pulses = 0;
                self.outside.realign(false);
                self.armed = None;
                self.outbox.push(Event::Start);
                self.queued = [None; 2];
                // The first step moves both chains on to their first slot
                self.chain_pos = [usize::MAX; 2];
                self.next = [0; 2];
                self.due = [0.0; 2];
                self.beat = 0.0;
                self.step = [None; 2];
                self.bar = None;
                self.lock(Locks::default());
                self.silence();
                self.skip = None;
                self.played = None;
                self.running = true;
            }
            Msg::Stop => {
                // Nothing may slide out of this note after the next start
                self.silence();
                if self.running {
                    self.outbox.push(Event::Stop);
                }
                self.armed = None;
                self.running = false;
                self.step = [None; 2];
                self.queued = [None; 2];
                self.bar = None;
                self.lock(Locks::default());
            }
            Msg::Cue(pattern) if !self.running => self.pattern = pattern,
            Msg::Cue(_) => {}
            Msg::Arm { from_start } => {
                self.armed = Some(from_start);
                self.outside.expect_start();
            }
            Msg::Queue(machine, pattern) => {
                self.queued[machine as usize] = pattern;
                self.look_ahead();
            }
            Msg::Realign => {
                if self.running && self.bar.is_none() {
                    self.bar = Some(((self.beat + ROUNDING) / BAR).floor() * BAR + BAR);
                    self.look_ahead();
                }
            }
            Msg::Hold(locks) => {
                if !self.running {
                    self.lock(locks);
                }
            }
            Msg::Audition { semitone, accent } => {
                self.bass.note_on(self.pitch(semitone), semitone, accent, false);
                self.sounding = Sounding::Audition(0.16 * self.rate);
                self.outbox.push(Event::Note { semitone, accent, slide: false });
            }
            Msg::Played(step) => self.played = Some(step),
            Msg::Play { semitone, accent, slide } => {
                // The key before may have ended with a stop
                let slide = slide && self.sounding != Sounding::Nothing;
                self.bass.note_on(self.pitch(semitone), semitone, accent, slide);
                self.sounding = Sounding::Key;
            }
            Msg::Release => {
                if self.sounding == Sounding::Key {
                    self.sounding = Sounding::Nothing;
                    self.bass.note_off();
                }
            }
            Msg::Hit { voice, accent } => self.drums.hit(voice, accent),
            Msg::Strike { voice, accent, skip } => {
                self.outbox.push(Event::Drum { voice, accent });
                self.drums.hit(voice, accent);
                self.skip = skip.map(|step| (voice, step));
            }
        }
    }

    /// What happened since the last call.
    pub fn events(&mut self) -> impl Iterator<Item = Event> + '_ {
        self.outbox.drain()
    }

    /// A pulse of the outside clock arrived `ago` samples before the next one played.
    /// True if it started the sequencer.
    pub fn pulse(&mut self, ago: f64) -> bool {
        self.outside.pulse(ago, self.running.then_some(self.beat * 24.0));
        let Some(from_start) = self.armed.take() else { return false };
        if from_start {
            self.handle(Msg::Run(self.pattern));
            self.outside.realign(true);
        } else {
            self.running = true;
            self.outside.realign(false);
        }
        true
    }

    /// Tempo of the outside clock.
    pub fn outside_bpm(&self) -> Option<f64> {
        self.outside.bpm()
    }

    pub fn tick(&mut self) -> f32 {
        self.outside.tick();
        let speed = self.outside.speed(self.song.knobs[TEMPO] as f64);
        if self.running {
            if let Some(bar) = self.bar.filter(|bar| self.beat + ROUNDING >= *bar) {
                self.bar = None;
                self.due = [bar; 2];
                self.next = [0; 2];
            }
            // Before the notes of a step, which would hold it up on a slow cable
            if self.beat * 24.0 + ROUNDING >= self.pulses as f64 {
                self.pulses += 1;
                self.outbox.push(Event::Clock);
            }
            for machine in Machine::ALL {
                if self.beat + ROUNDING >= self.start_of_next(machine) {
                    self.play_step(machine);
                }
            }
            self.beat += self.song.knobs[TEMPO] as f64 / 60.0 / self.rate * speed;
        }
        let over = match &mut self.sounding {
            Sounding::Step(start) => {
                let start = *start;
                let length = (self.start_of_next(Machine::Bass) - start) * NOTE_LENGTH;
                !self.held && self.beat + ROUNDING >= start + length
            }
            Sounding::Audition(left) => {
                *left -= 1.0;
                *left <= 0.0
            }
            Sounding::Nothing | Sounding::Key => false,
        };
        if over {
            self.silence();
        }
        let mut y = 0.0;
        for (m, sound) in [self.bass.tick(), self.drums.tick()].into_iter().enumerate() {
            let target = if self.song.machine_muted[m] { 0.0 } else { 1.0 };
            self.gain[m] += (target - self.gain[m]) * self.fade;
            y += sound * self.gain[m];
        }
        soft_knee(y * HEADROOM) as f32
    }

    fn timing(&self, machine: Machine) -> Timing {
        self.song.timing[machine as usize][self.pattern[machine as usize]]
    }

    /// Shuffle delays every second sixteenth of the clock, whatever step falls on it.
    fn start_of_next(&self, machine: Machine) -> f64 {
        let due = self.due[machine as usize];
        if let Some(bar) = self.bar.filter(|_| self.is_cut_short(machine)) {
            return bar;
        }
        let sixteenth = (due * 4.0).round();
        let off_beat = sixteenth % 2.0 == 1.0 && (due * 4.0 - sixteenth).abs() < 1e-6;
        if off_beat && !self.timing(machine).triplets {
            due + 0.25 * self.song.knobs[SHUFFLE] as f64 / 100.0
        } else {
            due
        }
    }

    /// Both start over before or at the next step.
    fn is_cut_short(&self, machine: Machine) -> bool {
        self.bar.is_some_and(|bar| self.due[machine as usize] + ROUNDING >= bar)
    }

    fn play_step(&mut self, machine: Machine) {
        let m = machine as usize;
        // The pattern may have become shorter in the meantime
        let step = if self.next[m] < self.timing(machine).steps { self.next[m] } else { 0 };
        if step == 0 {
            self.start_pattern(machine);
        }
        self.step[m] = Some(step);
        self.next[m] = step + 1;
        // On to the grid of this scale, even if the last step was in the other one
        let beats = self.timing(machine).beats();
        self.due[m] = ((self.due[m] / beats + 1e-6).floor() + 1.0) * beats;
        match machine {
            Machine::Bass => self.play_bass(step),
            Machine::Drums => self.play_drums(step),
        }
    }

    fn start_pattern(&mut self, machine: Machine) {
        let m = machine as usize;
        self.pattern[m] = self.following(machine);
        if self.song.in_track_mode(machine) {
            self.chain_pos[m] = self.next_link(machine);
        } else {
            self.queued[m] = None;
        }
    }

    fn next_link(&self, machine: Machine) -> usize {
        let m = machine as usize;
        self.chain_pos[m].wrapping_add(1) % self.song.chains[m].len
    }

    /// Pattern that plays when the current one ends.
    fn following(&self, machine: Machine) -> usize {
        let m = machine as usize;
        if self.song.in_track_mode(machine) {
            self.song.chains[m].slots[self.next_link(machine)] as usize
        } else {
            self.queued[m].unwrap_or(self.pattern[m])
        }
    }

    fn play_bass(&mut self, step: usize) {
        self.lock(self.song.locks[self.pattern[0]][step]);
        let played = self.played.take() == Some(step);
        let now = self.song.bass[self.pattern[0]][step];
        match now.gate {
            Gate::Rest => self.silence(),
            Gate::Tie => {
                if let Sounding::Step(start) = &mut self.sounding {
                    *start = self.beat;
                }
            }
            // It was struck by hand and from here on lasts like any other
            Gate::Note if played => {
                if let Sounding::Audition(_) = self.sounding {
                    self.sounding = Sounding::Step(self.beat);
                }
            }
            Gate::Note => {
                let semitone = now.semitone();
                let accent = now.accent || self.song.accents_all();
                let slide = self.held && self.sounding != Sounding::Nothing;
                self.bass.note_on(self.pitch(semitone), semitone, accent, slide);
                self.sounding = Sounding::Step(self.beat);
                // A muted machine is silent on other devices too
                self.outbox.push(match self.song.machine_muted[0] {
                    false => Event::Note { semitone, accent, slide },
                    true => Event::NoteOff,
                });
            }
        }
        self.look_ahead();
    }

    /// Finds out whether the note lasts until the next step. That depends on what comes next, so
    /// call it whenever that may have changed.
    fn look_ahead(&mut self) {
        let Some(step) = self.step[0] else { return };
        let now = self.song.bass[self.pattern[0]][step];
        let goes_on = self.next[0] < self.timing(Machine::Bass).steps && !self.is_cut_short(Machine::Bass);
        let next = match goes_on {
            true => self.song.bass[self.pattern[0]][self.next[0]],
            false => self.song.bass[self.following(Machine::Bass)][0],
        };
        self.glides = match now.gate {
            Gate::Note => now.slide,
            Gate::Tie => self.glides,
            Gate::Rest => false,
        };
        self.held = match next.gate {
            Gate::Note => self.glides,
            Gate::Tie => true,
            Gate::Rest => false,
        };
    }

    fn silence(&mut self) {
        self.sounding = Sounding::Nothing;
        self.held = false;
        self.bass.note_off();
        self.outbox.push(Event::NoteOff);
    }

    fn play_drums(&mut self, step: usize) {
        let pattern = self.song.drums[self.pattern[1]];
        // A hit played by hand is only skipped if its step comes next
        let skip = self.skip.take();
        let on = |v: usize| pattern[v] >> step & 1 == 1 && !self.song.voice_muted[v];
        for v in 1..pattern.len() {
            if !on(v) {
                continue;
            }
            if skip == Some((v, step)) {
                continue;
            }
            self.drums.hit(v, on(0));
            if !self.song.machine_muted[1] {
                self.outbox.push(Event::Drum { voice: v, accent: on(0) });
            }
        }
    }

    fn pitch(&self, semitone: i32) -> f64 {
        let tune = self.song.knobs[TUNE] as f64 / 50.0;
        440.0 * ((semitone as f64 - 33.0) / 12.0 + tune).exp2()
    }
}

/// Leaves quiet signals alone and rounds off everything above 0.7.
fn soft_knee(y: f64) -> f64 {
    let over = y.abs() - 0.7;
    if over <= 0.0 { y } else { y.signum() * (0.7 + 0.3 * (over / 0.3).tanh()) }
}

/// Smoothing factor of a one pole low pass.
fn one_pole(hz: f64, rate: f64) -> f64 {
    1.0 - (-std::f64::consts::TAU * hz / rate).exp()
}

/// Band limited step for the oscillator edges.
fn blep(p: f64, d: f64) -> f64 {
    if p < d {
        let p = p / d;
        p + p - p * p - 1.0
    } else if p > 1.0 - d {
        let p = (p - 1.0) / d;
        p * p + p + p + 1.0
    } else {
        0.0
    }
}

fn square(p: f64, d: f64) -> f64 {
    let raw = if p < 0.5 { 1.0 } else { -1.0 };
    raw + blep(p, d) - blep((p + 0.5).fract(), d)
}

/// Halves the sample rate and removes what would fold back.
struct HalfBand {
    /// Every other tap is zero, the rest is symmetrical
    taps: [f64; Self::PAIRS],
    past: [f64; Self::LEN],
    at: usize,
}

impl HalfBand {
    const PAIRS: usize = 8;
    const LEN: usize = 4 * Self::PAIRS;

    fn new() -> Self {
        use std::f64::consts::PI;
        let mut taps = std::array::from_fn(|i| {
            let n = (2 * i + 1) as f64;
            let window = 0.42 + 0.5 * (PI * n / 16.0).cos() + 0.08 * (PI * n / 8.0).cos();
            (PI * n / 2.0).sin() / (PI * n) * window
        });
        let sum: f64 = taps.iter().sum();
        taps = taps.map(|t| t * 0.25 / sum);
        HalfBand { taps, past: [0.0; Self::LEN], at: 0 }
    }

    fn run(&mut self, pair: [f64; 2]) -> f64 {
        for x in pair {
            self.past[self.at] = x;
            self.at = (self.at + 1) % Self::LEN;
        }
        let ago = |n: usize| self.past[(self.at + Self::LEN - 1 - n) % Self::LEN];
        let middle = 2 * Self::PAIRS - 1;
        let sides = self
            .taps
            .iter()
            .enumerate()
            .map(|(i, t)| t * (ago(middle - 2 * i - 1) + ago(middle + 2 * i + 1)));
        0.5 * ago(middle) + sides.sum::<f64>()
    }
}

/// Xorshift, white between -1 and 1.
struct Noise(u32);

impl Noise {
    fn new(seed: u32) -> Self {
        Noise(seed)
    }

    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f64 / (u32::MAX / 2) as f64 - 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::{CUTOFF, DRUM_MODE, ENVELOPE, MODE};
    use crate::song::{Chain, STEPS, parse_bass};

    const RATE: f64 = 48000.0;

    pub fn rms(x: &[f64]) -> f64 {
        (x.iter().map(|y| y * y).sum::<f64>() / x.len() as f64).sqrt()
    }

    /// Amplitude at one frequency.
    pub fn level(x: &[f64], hz: f64, rate: f64) -> f64 {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, y) in x.iter().enumerate() {
            let window = 1.0 - (std::f64::consts::TAU * i as f64 / x.len() as f64).cos();
            let (sin, cos) = (std::f64::consts::TAU * hz * i as f64 / rate).sin_cos();
            re += y * window * cos;
            im += y * window * sin;
        }
        2.0 * f64::hypot(re, im) / x.len() as f64
    }

    #[test]
    fn machines_are_about_equally_loud() {
        let only = |machine: Machine| {
            let mut song = Song::default();
            song.machine_muted[machine.other() as usize] = true;
            let mut e = running(song);
            let sound: Vec<f64> = (0..RATE as usize * 4).map(|_| e.tick() as f64).collect();
            rms(&sound)
        };
        let apart = 20.0 * (only(Machine::Drums) / only(Machine::Bass)).log10();
        assert!((0.0..4.0).contains(&apart), "drums are {apart} dB louder");
    }

    #[test]
    fn plays_at_any_sample_rate() {
        for rate in [8000.0, 16000.0, 22050.0, 44100.0, 96000.0] {
            let mut song = Song::default();
            (song.knobs[CUTOFF], song.knobs[ENVELOPE]) = (99, 99);
            let mut e = Engine::new(rate, song);
            e.handle(Msg::Run([0, 0]));
            assert!((0..rate as usize).all(|_| e.tick().is_finite()), "{rate} Hz");
        }
    }

    #[test]
    fn a_mute_fades_as_fast_at_any_sample_rate() {
        for rate in [44100.0, 48000.0, 96000.0] {
            let mut song = Song::default();
            let mut e = Engine::new(rate, song);
            song.machine_muted[0] = true;
            e.handle(Msg::Song(song));
            // 10 ms
            (0..rate as usize / 100).for_each(|_| _ = e.tick());
            assert!((e.gain[0] - 0.996f64.powi(480)).abs() < 1e-9, "{rate} Hz: {}", e.gain[0]);
            assert_eq!(e.gain[1], 1.0);
        }
    }

    #[test]
    fn a_change_of_scale_ends_on_the_grid() {
        let mut song = Song::default();
        song.knobs[SHUFFLE] = 0;
        let mut e = running(song);
        onsets(&mut e, 10_000);
        song.timing[0][0].triplets = true;
        e.handle(Msg::Song(song));
        onsets(&mut e, 10_000);
        song.timing[0][0].triplets = false;
        e.handle(Msg::Song(song));
        onsets(&mut e, 20_000);
        assert_eq!((e.due[0] * 4.0).fract(), 0.0);
    }

    #[test]
    fn a_hit_played_by_hand_costs_no_later_one() {
        let mut song = Song { drums: Default::default(), ..Song::default() };
        song.drums[0][1] = 0b10;
        song.voice_muted[1] = true;
        let mut e = running(song);
        e.tick();
        e.handle(Msg::Strike { voice: 1, accent: false, skip: Some(1) });
        onsets(&mut e, 20_000);
        assert_eq!(e.skip, None);
    }

    fn running(song: Song) -> Engine {
        let mut e = Engine::new(RATE, song);
        e.handle(Msg::Run([0, 0]));
        e
    }

    /// Sample numbers at which the steps start.
    fn onsets(e: &mut Engine, samples: usize) -> Vec<usize> {
        let mut last = None;
        let mut found = vec![];
        for i in 0..samples {
            e.tick();
            if e.step[0] != last {
                found.push(i);
                last = e.step[0];
            }
        }
        found
    }

    #[test]
    fn steps_are_on_time_and_do_not_drift() {
        let mut song = Song::default();
        song.knobs[TEMPO] = 128;
        song.knobs[SHUFFLE] = 0;
        let found = onsets(&mut running(song), RATE as usize * 15);
        for (i, at) in found.iter().enumerate() {
            let ideal = i as f64 * 15.0 / 128.0 * RATE;
            assert!((*at as f64 - ideal).abs() <= 1.0, "step {i} at {at}, not {ideal}");
        }
    }

    #[test]
    fn shuffle_keeps_the_bar_length() {
        let mut song = Song::default();
        song.knobs[TEMPO] = 120;
        song.knobs[SHUFFLE] = 50;
        let found = onsets(&mut running(song), RATE as usize * 3);
        assert_eq!(found[1], 9000);
        assert_eq!(found[2], 12000);
        assert_eq!(found[16], 96000);
    }

    #[test]
    fn slide_and_tie_hold_the_note() {
        let mut song = Song::default();
        song.bass[0] = parse_bass("0s 12 ~ 0 - 0");
        let mut e = running(song);
        let mut held = vec![];
        for step in 0..6 {
            while e.step[0] != Some(step) {
                e.tick();
            }
            held.push(e.held);
        }
        assert_eq!(held, [true, true, false, false, false, false]);
    }

    #[test]
    fn queued_pattern_waits_for_the_bar() {
        let mut e = running(Song::default());
        e.tick();
        e.handle(Msg::Queue(Machine::Bass, Some(3)));
        while e.step[0] != Some(15) {
            e.tick();
            assert_eq!(e.pattern[0], 0);
        }
        while e.step[0] != Some(0) {
            e.tick();
        }
        assert_eq!(e.pattern, [3, 0]);
        assert_eq!(e.queued[0], None);
    }

    #[test]
    fn chains_run_side_by_side() {
        let mut song = Song::default();
        song.knobs[MODE] = 1;
        song.knobs[DRUM_MODE] = 1;
        song.knobs[TEMPO] = 240;
        song.chains = [Chain::new(&[2, 5]), Chain::new(&[1, 3, 4])];
        let mut e = running(song);
        let mut bars = vec![];
        for _ in 0..4 {
            while e.step[0] != Some(0) {
                e.tick();
            }
            bars.push(e.pattern);
            while e.step[0] == Some(0) {
                e.tick();
            }
        }
        assert_eq!(bars, [[2, 1], [5, 3], [2, 4], [5, 1]]);
    }

    #[test]
    fn output_stays_in_range_at_the_extremes() {
        for all in [i32::MIN, i32::MAX] {
            let mut song = Song::default();
            for (k, c) in song.knobs.iter_mut().zip(&crate::controls::CONTROLS) {
                *k = all.clamp(c.min, c.max);
            }
            let mut e = running(song);
            for _ in 0..RATE as usize * 2 {
                let y = e.tick();
                assert!(y.is_finite() && y.abs() <= 1.0);
            }
        }
    }

    /// Steps of both machines, noted whenever one of them moves on.
    fn moves(e: &mut Engine, machine: Machine, count: usize) -> Vec<(usize, usize)> {
        let m = machine as usize;
        let mut found = vec![];
        let mut due = e.due[m];
        while found.len() < count {
            e.tick();
            if e.due[m] != due || found.is_empty() {
                due = e.due[m];
                found.push((e.pattern[m], e.step[m].unwrap()));
            }
        }
        found
    }

    #[test]
    fn triplets_are_on_time_and_do_not_drift() {
        let mut song = Song::default();
        song.knobs[TEMPO] = 133;
        song.knobs[SHUFFLE] = 60;
        song.timing[0][0] = Timing { steps: 12, triplets: true };
        for (i, at) in onsets(&mut running(song), RATE as usize * 60).iter().enumerate() {
            let ideal = i as f64 * 20.0 / 133.0 * RATE;
            assert!((*at as f64 - ideal).abs() <= 1.0, "step {i} at {at}, not {ideal}");
        }
    }

    #[test]
    fn twelve_triplets_take_as_long_as_sixteen_steps() {
        let mut song = Song::default();
        song.knobs[TEMPO] = 97;
        song.timing[0][0] = Timing { steps: 12, triplets: true };
        let mut e = running(song);
        for i in 0..RATE as usize * 30 {
            if i == RATE as usize * 9 {
                // Both have to follow a change of tempo in the middle of a step
                song.knobs[TEMPO] = 171;
                e.handle(Msg::Song(song));
            }
            let before = e.next;
            e.tick();
            let starts = |m: usize| e.step[m] == Some(0) && e.next[m] != before[m];
            assert_eq!(starts(0), starts(1), "sample {i}");
        }
    }

    #[test]
    fn machines_of_different_length_run_apart() {
        let mut song = Song::default();
        song.timing[0][0].steps = 5;
        let steps: Vec<_> = moves(&mut running(song), Machine::Bass, 12).iter().map(|m| m.1).collect();
        assert_eq!(steps, [0, 1, 2, 3, 4, 0, 1, 2, 3, 4, 0, 1]);
        let steps: Vec<_> = moves(&mut running(song), Machine::Drums, 17).iter().map(|m| m.1).collect();
        assert_eq!(steps[14..], [14, 15, 0]);
    }

    #[test]
    fn a_pattern_of_one_step_repeats() {
        let mut song = Song::default();
        song.timing[0][0].steps = 1;
        song.knobs[MODE] = 1;
        song.chains[0] = Chain::new(&[0, 0, 1]);
        assert_eq!(moves(&mut running(song), Machine::Bass, 4), [(0, 0), (0, 0), (1, 0), (1, 1)]);
    }

    #[test]
    fn chains_change_when_their_own_pattern_ends() {
        let mut song = Song::default();
        song.knobs[MODE] = 1;
        song.chains[0] = Chain::new(&[2, 5]);
        song.timing[0][2].steps = 3;
        song.timing[0][5] = Timing { steps: 2, triplets: true };
        let mut e = running(song);
        assert_eq!(moves(&mut e, Machine::Bass, 6), [(2, 0), (2, 1), (2, 2), (5, 0), (5, 1), (2, 0)]);
        assert_eq!(e.pattern[1], 0);
    }

    #[test]
    fn shortening_a_running_pattern_starts_it_over() {
        let mut song = Song::default();
        let mut e = running(song);
        moves(&mut e, Machine::Bass, 11);
        song.timing[0][0].steps = 4;
        e.handle(Msg::Song(song));
        assert_eq!(moves(&mut e, Machine::Bass, 3)[1..], [(0, 0), (0, 1)]);
    }

    #[test]
    fn locks_count_for_their_step_only() {
        let mut song = Song::default();
        song.locks[0][2].set(CUTOFF, 90);
        let mut e = running(song);
        let mut heard = vec![];
        for step in 0..STEPS {
            while e.step[0] != Some(step) {
                e.tick();
            }
            // Turning another knob must not drop the lock
            song.knobs[SHUFFLE] = step as i32;
            e.handle(Msg::Song(song));
            heard.push(e.locks.apply(e.song.knobs)[CUTOFF]);
        }
        let start = Song::default().knobs[CUTOFF];
        assert_eq!(heard[..4], [start, start, 90, start]);
        assert!(heard[4..].iter().all(|v| *v == start));

        while e.step[0] != Some(2) {
            e.tick();
        }
        e.handle(Msg::Stop);
        assert!(e.locks.is_empty());
    }

    #[test]
    fn a_lock_changes_the_sound_and_lets_go_again() {
        let mut song = Song::default();
        song.bass[0] = parse_bass("- - - - 0");
        let plain: Vec<_> = {
            let mut e = running(song);
            (0..RATE as usize).map(|_| e.tick()).collect()
        };
        song.locks[0][4].set(CUTOFF, 99);
        let mut e = running(song);
        let locked: Vec<_> = (0..RATE as usize).map(|_| e.tick()).collect();
        let first = plain.iter().zip(&locked).position(|(a, b)| a != b).unwrap();
        let step = 15.0 / song.knobs[TEMPO] as f64 * RATE;
        assert!((first as f64 - step * 4.0).abs() < 200.0, "{first}");
    }

    fn song(patterns: &[&str]) -> Song {
        let mut song = Song::default();
        (song.knobs[TEMPO], song.knobs[SHUFFLE]) = (120, 0);
        song.machine_muted[1] = true;
        for (pattern, text) in song.bass.iter_mut().zip(patterns) {
            *pattern = parse_bass(text);
        }
        song
    }

    /// Level of each of the next steps of 6000 samples.
    fn levels(e: &mut Engine, steps: usize) -> Vec<f64> {
        let mut tick = || {
            let _ = e.outbox.drain();
            e.tick() as f64
        };
        (0..steps).map(|_| rms(&std::array::from_fn::<_, 6000, _>(|_| tick()))).collect()
    }

    const LAST: &str = "- - - - - - - - - - - - - - - ";

    /// Notes sent to other devices, with whether they slide.
    fn notes(e: &mut Engine, samples: usize) -> Vec<(i32, bool)> {
        let mut found = vec![];
        for _ in 0..samples {
            e.tick();
            found.extend(e.events().filter_map(|event| match event {
                Event::Note { semitone, slide, .. } => Some((semitone, slide)),
                _ => None,
            }));
        }
        found
    }

    #[test]
    fn the_clock_goes_out_before_the_notes_of_its_step() {
        let mut song = Song::default();
        (song.knobs[TEMPO], song.knobs[SHUFFLE]) = (120, 0);
        let mut e = running(song);
        e.events().for_each(drop);
        let mut full = 0;
        for i in 0..96_000 {
            e.tick();
            let sent: Vec<_> = e.events().collect();
            if sent.len() > 1 && sent.contains(&Event::Clock) {
                assert_eq!(sent[0], Event::Clock, "sample {i}: {sent:?}");
                let has = |wanted: fn(&Event) -> bool| sent.iter().any(wanted);
                full += (has(|e| matches!(e, Event::Note { .. })) && has(|e| matches!(e, Event::Drum { .. })))
                    as usize;
            }
        }
        assert!(full > 4, "{full} steps with bass, drums and a pulse");
    }

    #[test]
    fn a_note_goes_on_into_the_next_pattern_of_the_chain() {
        let last = |text: &str| format!("{LAST}{text}");
        for (first, second, expected) in [
            ("0s", "12", vec![(0, false), (12, true)]),
            ("0", "12", vec![(0, false), (12, false)]),
            ("0", "~", vec![(0, false)]),
            ("~", "5", vec![(5, false)]),
        ] {
            let mut song = song(&[&last(first), second]);
            song.knobs[MODE] = 1;
            song.chains[0] = Chain::new(&[0, 1]);
            let mut e = running(song);
            assert_eq!(notes(&mut e, 6000 * 17), expected, "{first} then {second}");
            e.handle(Msg::Run([0, 0]));
            let heard = levels(&mut e, 18);
            assert!(heard[16] > 0.01, "{first} then {second}: {heard:?}");
            assert!(heard[17] < heard[16] / 5.0, "{first} then {second}: {heard:?}");
        }
    }

    #[test]
    fn a_pattern_queued_at_the_last_moment_counts() {
        let first = format!("0 {}0s", &LAST[2..]);
        let song = song(&[&first, "- 3", "7"]);
        // Until then the note would have gone on into the same pattern, or into the third
        for before in [None, Some(2)] {
            let mut e = running(song);
            levels(&mut e, 1);
            e.handle(Msg::Queue(Machine::Bass, before));
            levels(&mut e, 14);
            notes(&mut e, 5900);
            assert!(e.held);
            e.handle(Msg::Queue(Machine::Bass, Some(1)));
            notes(&mut e, 2);
            assert_eq!(e.sounding, Sounding::Nothing);
        }
        // The other way round the note has ended already, so the next one starts afresh
        let mut e = running(song);
        levels(&mut e, 1);
        e.handle(Msg::Queue(Machine::Bass, Some(1)));
        levels(&mut e, 14);
        notes(&mut e, 5900);
        e.handle(Msg::Queue(Machine::Bass, Some(2)));
        assert_eq!(notes(&mut e, 200), [(7, false)]);
        assert!(levels(&mut e, 1)[0] > 0.01);
        // Early enough it slides
        let mut e = running(song);
        levels(&mut e, 1);
        e.handle(Msg::Queue(Machine::Bass, Some(1)));
        levels(&mut e, 14);
        notes(&mut e, 1000);
        e.handle(Msg::Queue(Machine::Bass, Some(2)));
        assert_eq!(notes(&mut e, 5100), [(7, true)]);
    }

    #[test]
    fn track_mode_switched_at_the_last_moment_counts() {
        let mut song = song(&[&format!("{LAST}0s"), "7"]);
        song.chains[0] = Chain::new(&[1]);
        let mut e = running(song);
        levels(&mut e, 15);
        notes(&mut e, 1000);
        assert!(!e.held);
        song.knobs[MODE] = 1;
        e.handle(Msg::Song(song));
        assert_eq!(notes(&mut e, 5100), [(7, true)]);
    }

    #[test]
    fn a_held_note_slides_on() {
        assert_eq!(notes(&mut running(song(&["0s ~ ~ 12 3"])), 30_000), [(0, false), (12, true), (3, false)]);
        assert_eq!(notes(&mut running(song(&["0 ~ 12"])), 18_000), [(0, false), (12, false)]);
    }

    #[test]
    fn nothing_slides_out_of_a_note_that_was_stopped() {
        let mut e = running(song(&["0s 12"]));
        notes(&mut e, 3000);
        e.handle(Msg::Stop);
        levels(&mut e, 2);
        e.handle(Msg::Arm { from_start: false });
        e.pulse(0.0);
        assert_eq!(notes(&mut e, 3100), [(12, false)]);
        assert!(levels(&mut e, 1)[0] > 0.01);
    }

    #[test]
    fn a_key_held_across_a_stop_does_not_silence_the_next() {
        let mut e = Engine::new(RATE, song(&[]));
        let key = |semitone, slide| Msg::Play { semitone, accent: false, slide };
        e.handle(key(0, false));
        levels(&mut e, 1);
        e.handle(Msg::Stop);
        assert!(levels(&mut e, 2)[1] < 1e-4);
        e.handle(key(12, true));
        assert!(levels(&mut e, 1)[0] > 0.01);
    }

    #[test]
    fn letting_go_of_a_key_does_not_end_a_step() {
        let mut e = running(song(&["- 0 ~ ~"]));
        e.handle(Msg::Play { semitone: 0, accent: false, slide: false });
        levels(&mut e, 2);
        e.handle(Msg::Release);
        assert!(levels(&mut e, 1)[0] > 0.01);
    }

    #[test]
    fn a_note_ends_well_before_the_next_at_any_shuffle() {
        for shuffle in [0, 45, 60] {
            let mut song = song(&["0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0"]);
            (song.knobs[TEMPO], song.knobs[SHUFFLE]) = (240, shuffle);
            let mut e = running(song);
            let mut ended = 0;
            for i in 0..48_000 {
                let before = e.sounding;
                e.tick();
                match (before, e.sounding) {
                    (Sounding::Step(_), Sounding::Nothing) => ended = i,
                    (Sounding::Nothing, Sounding::Step(_)) if i > 0 => {
                        assert!(i - ended > 500, "shuffle {shuffle}: {} samples", i - ended)
                    }
                    (Sounding::Step(a), Sounding::Step(b)) => assert_eq!(a, b, "shuffle {shuffle}"),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn both_start_over_at_the_next_bar() {
        let mut song = song(&["", "7"]);
        song.machine_muted[1] = false;
        song.timing[0][0] = Timing { steps: 16, triplets: true };
        song.timing[1][0].steps = 7;
        let mut e = running(song);
        levels(&mut e, 5);
        e.handle(Msg::Queue(Machine::Bass, Some(1)));
        e.handle(Msg::Realign);
        levels(&mut e, 10);
        e.handle(Msg::Realign);
        for _ in 0..5990 {
            e.tick();
        }
        assert_ne!(e.step, [Some(0); 2]);
        assert_eq!(e.pattern[0], 0);
        for _ in 0..20 {
            e.tick();
        }
        assert_eq!((e.step, e.pattern, e.queued), ([Some(0); 2], [1, 0], [None; 2]));
        assert_eq!(e.bar, None);
        // No second start at the bar after
        levels(&mut e, 16);
        assert_eq!(e.step, [Some(0), Some(2)]);
    }

    #[test]
    fn a_note_knows_that_the_bar_cuts_its_pattern_short() {
        let mut song = song(&["0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0"]);
        song.timing[0][0].steps = 9;
        song.bass[0][6].slide = true;
        song.bass[0][0].note = 12;
        let mut e = running(song);
        e.handle(Msg::Realign);
        let heard = notes(&mut e, 6000 * 16 + 10);
        assert_eq!(heard[15..], [(0, false), (12, true)]);
    }

    #[test]
    fn a_realign_while_stopped_is_forgotten() {
        let mut e = Engine::new(RATE, song(&[]));
        e.handle(Msg::Realign);
        assert_eq!(e.bar, None);
        e.handle(Msg::Run([0, 0]));
        e.handle(Msg::Realign);
        e.handle(Msg::Stop);
        assert_eq!(e.bar, None);
    }

    #[test]
    fn a_recorded_note_is_not_struck_twice() {
        let mut song = Song::default();
        song.bass[0] = parse_bass("- 5 -");
        for (played, notes) in [(1, 1), (9, 2)] {
            let mut e = running(song);
            while e.beat < 0.2 {
                e.tick();
            }
            e.events().for_each(drop);
            e.handle(Msg::Audition { semitone: 5, accent: false });
            e.handle(Msg::Played(played));
            while e.step[0] != Some(2) {
                e.tick();
            }
            assert_eq!(e.events().filter(|e| matches!(e, Event::Note { .. })).count(), notes);
        }
    }

    #[test]
    fn a_recorded_note_slides_and_ends_like_any_other() {
        for (text, next) in [("- 5s 7", (7, true)), ("- 5 7", (7, false))] {
            let mut e = running(song(&[text]));
            notes(&mut e, 5000);
            e.handle(Msg::Audition { semitone: 5, accent: false });
            e.handle(Msg::Played(1));
            assert_eq!(notes(&mut e, 8000), [(5, false), next], "{text}");
        }
    }
}
