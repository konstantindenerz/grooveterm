//! Sequencer and mixer. Runs inside the audio callback, so nothing here allocates or locks.

mod bass;
mod drums;
mod sync;

use crate::controls::{Machine, SHUFFLE, TEMPO, TUNE};
use crate::song::{Gate, Locks, Song, Timing};
use bass::Bass;
use drums::Drums;
pub use drums::kick_shape;
pub use sync::Event;
use sync::{Follower, Outbox};

// Boxing the song would mean freeing memory on the audio thread
#[allow(clippy::large_enum_variant)]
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
    Audition {
        semitone: i32,
        accent: bool,
    },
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
    locks: Locks,
    /// Samples until the bass note ends
    gate: Option<f64>,
    held: bool,
    skip: Option<(usize, usize)>,
    gain: [f64; 2],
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
            locks: Locks::default(),
            gate: None,
            held: false,
            skip: None,
            gain: [1.0; 2],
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
                self.lock(Locks::default());
                self.held = false;
                self.skip = None;
                self.running = true;
            }
            Msg::Stop => {
                if self.running {
                    self.outbox.push(Event::NoteOff);
                    self.outbox.push(Event::Stop);
                }
                self.armed = None;
                self.running = false;
                self.step = [None; 2];
                self.queued = [None; 2];
                self.lock(Locks::default());
                self.gate = None;
                self.bass.note_off();
            }
            Msg::Cue(pattern) if !self.running => self.pattern = pattern,
            Msg::Cue(_) => {}
            Msg::Arm { from_start } => self.armed = Some(from_start),
            Msg::Queue(machine, pattern) => self.queued[machine as usize] = pattern,
            Msg::Hold(locks) => {
                if !self.running {
                    self.lock(locks);
                }
            }
            Msg::Audition { semitone, accent } => {
                self.bass.note_on(self.pitch(semitone), semitone, accent, false);
                self.gate = Some(0.16 * self.rate);
                self.outbox.push(Event::Note { semitone, accent, slide: false });
            }
            Msg::Play { semitone, accent, slide } => {
                self.gate = None;
                self.bass.note_on(self.pitch(semitone), semitone, accent, slide);
            }
            Msg::Release => self.bass.note_off(),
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
            for machine in Machine::ALL {
                if self.beat + ROUNDING >= self.start_of_next(machine) {
                    self.play_step(machine);
                }
            }
            if self.beat * 24.0 + ROUNDING >= self.pulses as f64 {
                self.pulses += 1;
                self.outbox.push(Event::Clock);
            }
            self.beat += self.song.knobs[TEMPO] as f64 / 60.0 / self.rate * speed;
        }
        if let Some(left) = &mut self.gate {
            *left -= speed;
            if *left <= 0.0 {
                self.gate = None;
                self.bass.note_off();
                self.outbox.push(Event::NoteOff);
            }
        }
        let mut y = 0.0;
        for (m, sound) in [self.bass.tick(), self.drums.tick()].into_iter().enumerate() {
            let target = if self.song.machine_muted[m] { 0.0 } else { 1.0 };
            self.gain[m] += (target - self.gain[m]) * 0.004;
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
        let sixteenth = (due * 4.0).round();
        let off_beat = sixteenth % 2.0 == 1.0 && (due * 4.0 - sixteenth).abs() < 1e-6;
        if off_beat && !self.timing(machine).triplets {
            due + 0.25 * self.song.knobs[SHUFFLE] as f64 / 100.0
        } else {
            due
        }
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
        if self.song.in_track_mode(machine) {
            let chain = self.song.chains[m].as_slice();
            self.chain_pos[m] = self.chain_pos[m].wrapping_add(1) % chain.len();
            self.pattern[m] = chain[self.chain_pos[m]] as usize;
        } else if let Some(p) = self.queued[m].take() {
            self.pattern[m] = p;
        }
    }

    fn play_bass(&mut self, step: usize) {
        let timing = self.timing(Machine::Bass);
        self.lock(self.song.locks[self.pattern[0]][step]);
        let pattern = &self.song.bass[self.pattern[0]];
        let (now, next) = (pattern[step], pattern[(step + 1) % timing.steps]);
        if now.gate == Gate::Rest {
            self.held = false;
            self.gate = None;
            self.bass.note_off();
            self.outbox.push(Event::NoteOff);
            return;
        }
        if now.is_note() {
            let semitone = now.semitone();
            let accent = now.accent || self.song.accent_all;
            self.bass.note_on(self.pitch(semitone), semitone, accent, self.held);
            // A muted machine is silent on other devices too
            self.outbox.push(match self.song.machine_muted[0] {
                false => Event::Note { semitone, accent, slide: self.held },
                true => Event::NoteOff,
            });
        }
        self.held = next.gate == Gate::Tie || (now.is_note() && now.slide && next.is_note());
        self.gate = (!self.held).then(|| {
            let samples = timing.beats() * 60.0 / self.song.knobs[TEMPO] as f64 * self.rate;
            samples * 0.55
        });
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
}
