//! Sequencer and mixer. Runs inside the audio callback, so nothing here allocates or locks.

mod bass;
mod drums;

use crate::controls::{Machine, SHUFFLE, TEMPO, TUNE};
use crate::song::{Gate, STEPS, Song};
use bass::Bass;
use drums::Drums;

// Boxing the song would mean freeing memory on the audio thread
#[allow(clippy::large_enum_variant)]
pub enum Msg {
    Song(Song),
    /// Start with these patterns
    Run([usize; 2]),
    Stop,
    /// Change the pattern of a machine at the end of the bar. `None` takes it back
    Queue(Machine, Option<usize>),
    Audition {
        semitone: i32,
        accent: bool,
    },
    /// Play a drum by hand. `skip` is a step that was just recorded and is still to come
    Strike {
        voice: usize,
        accent: bool,
        skip: Option<usize>,
    },
}

pub struct Engine {
    rate: f64,
    song: Song,
    bass: Bass,
    drums: Drums,
    running: bool,
    /// Step that sounds right now
    pub step: Option<usize>,
    pub pattern: [usize; 2],
    pub queued: [Option<usize>; 2],
    pub chain_pos: [usize; 2],
    next: usize,
    /// Samples until the next step
    wait: f64,
    /// Samples until the bass note ends
    gate: Option<f64>,
    held: bool,
    skip: Option<(usize, usize)>,
    gain: [f64; 2],
}

impl Engine {
    pub fn new(rate: f64, song: Song) -> Self {
        let mut e = Engine {
            rate,
            song,
            bass: Bass::new(rate),
            drums: Drums::new(rate),
            running: false,
            step: None,
            pattern: [0; 2],
            queued: [None; 2],
            chain_pos: [0; 2],
            next: 0,
            wait: 0.0,
            gate: None,
            held: false,
            skip: None,
            gain: [1.0; 2],
        };
        e.set_song(song);
        e
    }

    fn set_song(&mut self, song: Song) {
        self.song = song;
        self.bass.set(&self.song.knobs);
        self.drums.set(&self.song.knobs);
    }

    pub fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Song(song) => self.set_song(song),
            Msg::Run(pattern) => {
                self.pattern = pattern;
                self.queued = [None; 2];
                // The first bar moves both chains on to their first slot
                self.chain_pos = [usize::MAX; 2];
                self.next = 0;
                self.wait = 0.0;
                self.held = false;
                self.skip = None;
                self.running = true;
            }
            Msg::Stop => {
                self.running = false;
                self.step = None;
                self.queued = [None; 2];
                self.gate = None;
                self.bass.note_off();
            }
            Msg::Queue(machine, pattern) => self.queued[machine as usize] = pattern,
            Msg::Audition { semitone, accent } => {
                self.bass.note_on(self.pitch(semitone), semitone, accent, false);
                self.gate = Some(0.16 * self.rate);
            }
            Msg::Strike { voice, accent, skip } => {
                self.drums.hit(voice, accent);
                self.skip = skip.map(|step| (voice, step));
            }
        }
    }

    pub fn tick(&mut self) -> f32 {
        if self.running {
            if self.wait <= 0.0 {
                self.play_step();
            }
            self.wait -= 1.0;
        }
        if let Some(left) = &mut self.gate {
            *left -= 1.0;
            if *left <= 0.0 {
                self.gate = None;
                self.bass.note_off();
            }
        }
        let mut y = 0.0;
        for (m, sound) in [self.bass.tick(), self.drums.tick()].into_iter().enumerate() {
            let target = if self.song.machine_muted[m] { 0.0 } else { 1.0 };
            self.gain[m] += (target - self.gain[m]) * 0.004;
            y += sound * self.gain[m];
        }
        soft_knee(y) as f32
    }

    fn play_step(&mut self) {
        let step = self.next;
        if step == 0 {
            self.start_bar();
        }
        self.step = Some(step);
        self.next = (step + 1) % STEPS;

        let length = 15.0 / self.song.knobs[TEMPO] as f64 * self.rate;
        let shuffle = length * self.song.knobs[SHUFFLE] as f64 / 100.0;
        self.wait += if step % 2 == 0 { length + shuffle } else { length - shuffle };

        self.play_bass(step, length);
        self.play_drums(step);
    }

    fn start_bar(&mut self) {
        for machine in Machine::ALL {
            let m = machine as usize;
            if self.song.in_track_mode(machine) {
                let chain = self.song.chains[m].as_slice();
                self.chain_pos[m] = self.chain_pos[m].wrapping_add(1) % chain.len();
                self.pattern[m] = chain[self.chain_pos[m]] as usize;
            } else if let Some(p) = self.queued[m].take() {
                self.pattern[m] = p;
            }
        }
    }

    fn play_bass(&mut self, step: usize, length: f64) {
        let pattern = &self.song.bass[self.pattern[0]];
        let (now, next) = (pattern[step], pattern[(step + 1) % STEPS]);
        if now.gate == Gate::Rest {
            self.held = false;
            self.gate = None;
            self.bass.note_off();
            return;
        }
        if now.is_note() {
            let semitone = now.semitone();
            let accent = now.accent || self.song.accent_all;
            self.bass.note_on(self.pitch(semitone), semitone, accent, self.held);
        }
        self.held = next.gate == Gate::Tie || (now.is_note() && now.slide && next.is_note());
        self.gate = (!self.held).then_some(length * 0.55);
    }

    fn play_drums(&mut self, step: usize) {
        let pattern = self.song.drums[self.pattern[1]];
        let on = |v: usize| pattern[v] >> step & 1 == 1 && !self.song.voice_muted[v];
        for v in 1..pattern.len() {
            if !on(v) {
                continue;
            }
            if self.skip == Some((v, step)) {
                self.skip = None;
                continue;
            }
            self.drums.hit(v, on(0));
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
    use crate::controls::{DRUM_MODE, MODE};
    use crate::song::{Chain, parse_bass};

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
            if e.step != last {
                found.push(i);
                last = e.step;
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
            while e.step != Some(step) {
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
        while e.step != Some(15) {
            e.tick();
            assert_eq!(e.pattern[0], 0);
        }
        while e.step != Some(0) {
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
            while e.step != Some(0) {
                e.tick();
            }
            bars.push(e.pattern);
            while e.step == Some(0) {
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
}
