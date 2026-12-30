//! One voice: saw or square into a diode ladder with feedback, twice oversampled.
//!
//! Times and ranges follow the TB-303 and its Devil Fish modification. The shape of the square,
//! the coupled ladder and the high pass in its feedback path come from Open303.

use super::{HalfBand, Noise, blep, one_pole, square};
use crate::controls::*;
use std::f64::consts::{PI, SQRT_2, TAU};

/// Feedback at which the ladder starts to whistle
const FULL_FEEDBACK: f64 = 17.0;
/// Takes the feedback out of the low notes and keeps their bottom end
const FEEDBACK_HIGH_PASS_HZ: f64 = 150.0;
const COUPLING_HZ: [f64; 2] = [30.0, 15.0];
/// Oscillator level that leaves the ladder nearly linear
const NORMAL_DRIVE: f64 = 0.15;

pub struct Bass {
    rate: f64,
    c: Coefs,
    knobs: Smooth,
    phase: f64,
    sub_phase: f64,
    freq: f64,
    target: f64,
    semitone: f64,
    /// Main envelope, moves the filter
    env: f64,
    amp: f64,
    attack: f64,
    gate: bool,
    accented: bool,
    sliding: bool,
    sweep: AccentSweep,
    punch: f64,
    ladder: Ladder,
    coupling: [HighPass; 2],
    out: f64,
    muffled: f64,
    decimator: HalfBand,
    noise: Noise,
}

/// Settings that would click or step if they changed at once.
#[derive(Clone, Copy, Default)]
struct Settings {
    /// Resting cutoff in octaves above 1 Hz
    base: f64,
    octaves: f64,
    /// Feedback, 1 starts to whistle
    reso: f64,
    /// Position of the RESO knob, its second half sits in the accent circuit
    reso_knob: f64,
    drive: f64,
    makeup: f64,
    accent: f64,
    tracking: f64,
    fm: f64,
    volume: f64,
}

#[derive(Default)]
struct Smooth {
    now: Settings,
    target: Settings,
    speed: f64,
}

impl Smooth {
    fn step(&mut self) {
        let Settings { base, octaves, reso, reso_knob, drive, makeup, accent, tracking, fm, volume } =
            &mut self.now;
        let to = &self.target;
        for (now, to) in [
            (base, to.base),
            (octaves, to.octaves),
            (reso, to.reso),
            (reso_knob, to.reso_knob),
            (drive, to.drive),
            (makeup, to.makeup),
            (accent, to.accent),
            (tracking, to.tracking),
            (fm, to.fm),
            (volume, to.volume),
        ] {
            *now += (to - *now) * self.speed;
        }
    }
}

/// Times and switches as numbers the inner loop can use.
#[derive(Default)]
struct Coefs {
    env_fall: f64,
    env_fall_accent: f64,
    amp_fall: f64,
    release: f64,
    glide: f64,
    attack: f64,
    attack_accent: f64,
    punch_rise: f64,
    square: bool,
    sub: Option<f64>,
    muffler: Option<(f64, f64, f64)>,
}

fn saw(p: f64, d: f64) -> f64 {
    2.0 * p - 1.0 - blep(p, d)
}

/// The square is an overdriven saw: one hard edge, one soft one, and not quite symmetrical.
fn shaped_square(p: f64, d: f64) -> f64 {
    (69.98 * (2.0 * p - 1.0) + 4.37).tanh() - blep(p, d)
}

impl Bass {
    pub fn new(sample_rate: f64) -> Self {
        let rate = sample_rate * 2.0;
        Bass {
            rate,
            c: Coefs::default(),
            knobs: Smooth { speed: one_pole(20.0, sample_rate), ..Default::default() },
            phase: 0.0,
            sub_phase: 0.0,
            freq: 65.0,
            target: 65.0,
            semitone: 0.0,
            env: 0.0,
            amp: 0.0,
            attack: 0.0,
            gate: false,
            accented: false,
            sliding: false,
            sweep: AccentSweep::default(),
            punch: 0.0,
            ladder: Ladder::new(rate),
            coupling: COUPLING_HZ.map(|hz| HighPass::new(hz, rate)),
            out: 0.0,
            muffled: 0.0,
            decimator: HalfBand::new(),
            noise: Noise::new(0x303),
        }
    }

    pub fn set(&mut self, knobs: &Knobs) {
        let k = |i: usize| knobs[i] as f64 / 99.0;
        let fall = |seconds: f64| (-1.0 / (seconds * self.rate)).exp();
        let rise = |seconds: f64| 1.0 - fall(seconds);
        let octaves = k(ENVELOPE) * 5.5;
        let drive = NORMAL_DRIVE * 66.6 * k(DRIVE).powf(6.15);
        // The last position is the plain machine, the other two let the filter whistle
        let top = if knobs[ACCENT_SWEEP] == 2 { 0.99 } else { 1.1 };
        self.knobs.target = Settings {
            // The envelope also pulls the resting point down, as in the original circuit
            base: 100f64.log2() + k(CUTOFF) * 5.6 - 0.294 * octaves,
            octaves,
            reso: top * (1.0 - (-3.0 * k(RESO)).exp()) / (1.0 - (-3f64).exp()),
            reso_knob: k(RESO),
            drive: if knobs[DRIVE] > 0 { drive } else { 0.0 },
            makeup: 1.0 / NORMAL_DRIVE / (drive / NORMAL_DRIVE).max(1.0).sqrt(),
            accent: k(ACCENT),
            tracking: k(TRACKING),
            fm: k(FILTER_FM).powi(2) * 14.0,
            volume: k(VOLUME).powi(2) * 1.1,
        };
        self.sweep.set(knobs[SWEEP_SPEED] as usize, knobs[ACCENT_SWEEP] > 0, self.rate / 2.0);
        self.c = Coefs {
            env_fall: fall(0.015 * 200f64.powf(k(NORMAL_DECAY))),
            env_fall_accent: fall(0.015 * 200f64.powf(k(ACCENT_DECAY))),
            amp_fall: if knobs[DECAY] >= 99 { 1.0 } else { fall(0.008 * 200f64.powf(k(DECAY))) },
            release: fall(0.004),
            glide: rise(0.022 * (1.0 + 5.0 * k(SLIDE))),
            attack: rise(0.0003 * 100f64.powf(k(SOFT_ATTACK))),
            attack_accent: rise(0.0006),
            punch_rise: rise(0.00155),
            square: knobs[WAVEFORM] == 1,
            sub: (knobs[SUB_OSC] > 0).then(|| 2f64.powi(4 - knobs[SUB_OSC])),
            muffler: match knobs[MUFFLER] {
                1 => Some((2.5, 1.6, one_pole(5000.0, self.rate))),
                2 => Some((6.0, 2.2, one_pole(2200.0, self.rate))),
                _ => None,
            },
        };
        if self.knobs.now.base == 0.0 {
            self.knobs.now = self.knobs.target;
        }
    }

    /// A slid note keeps the envelopes running, but its accent counts from here on. There is
    /// nothing to slide from once the last note has ended, so that one is struck.
    pub fn note_on(&mut self, freq: f64, semitone: i32, accent: bool, slide: bool) {
        self.target = freq;
        self.semitone = semitone as f64;
        self.sliding = slide && self.gate;
        self.accented = accent;
        if self.sliding {
            return;
        }
        // Locks count from the first sample. The note starts silent, so nothing clicks
        let volume = self.knobs.now.volume;
        self.knobs.now = Settings { volume, ..self.knobs.target };
        self.freq = freq;
        self.env = 1.0;
        self.amp = 1.0;
        self.attack = 0.0;
        self.gate = true;
    }

    pub fn note_off(&mut self) {
        self.gate = false;
    }

    pub fn tick(&mut self) -> f64 {
        self.knobs.step();
        let k = self.knobs.now;
        self.env *= (if self.accented { self.c.env_fall_accent } else { self.c.env_fall }).powi(2);
        let accent = if self.accented { self.env * k.accent } else { 0.0 };
        let octaves = k.base
            + k.octaves * self.env
            + self.sweep.tick(accent, k.reso_knob)
            + k.tracking * self.semitone / 12.0;
        let cutoff = octaves.exp2();
        let pair = [self.half_tick(cutoff, accent), self.half_tick(cutoff, accent)];
        (self.decimator.run(pair) * k.volume).tanh()
    }

    fn half_tick(&mut self, cutoff: f64, accent: f64) -> f64 {
        let c = &self.c;
        let k = &self.knobs.now;
        if self.sliding {
            // The capacitor sits on the pitch voltage, so up and down take the same way
            self.freq *= (self.target / self.freq).powf(c.glide);
        }
        let d = self.freq / self.rate;
        self.phase = (self.phase + d).fract();
        let mut wave = if c.square { 0.7 * shaped_square(self.phase, d) } else { saw(self.phase, d) };
        if let Some(divide) = c.sub {
            let d = d / divide;
            self.sub_phase = (self.sub_phase + d).fract();
            wave = 0.7 * (wave + square(self.sub_phase, d));
        }
        let wave = self.coupling[0].run(wave) * k.drive + self.noise.next() * 2e-6;

        let fm = 1.0 + (k.fm * self.out).max(-0.9);
        let cutoff = (cutoff * fm).clamp(20.0, 18000_f64.min(0.45 * self.rate));
        // Wide open it would only whistle above everything else
        let reso = k.reso.min(1.1 - 0.08 * ((cutoff - 3000.0) / 7000.0).clamp(0.0, 1.0));
        let filtered = self.ladder.run(wave, cutoff, reso * FULL_FEEDBACK) * k.makeup * (1.0 + k.reso);
        let filtered = self.coupling[1].run(filtered);

        self.punch += (accent - self.punch) * c.punch_rise;
        if self.gate {
            self.amp *= c.amp_fall;
            let rise = if self.accented { c.attack_accent } else { c.attack };
            self.attack += (1.0 - self.attack) * rise;
        } else {
            self.attack *= c.release;
        }
        self.out = filtered * self.attack * (0.7 * self.amp + 0.3 * self.env * self.amp + 2.4 * self.punch);

        match c.muffler {
            Some((gain, level, smooth)) => {
                self.muffled += ((self.out * gain).tanh() / level - self.muffled) * smooth;
                self.muffled
            }
            None => self.out,
        }
    }
}

/// The network that makes accents wow: the main envelope charges a capacitor through a diode, and
/// the second half of the RESO knob picks the voltage between the two ends. Turned down, the
/// filter follows the envelope. Turned up it follows the capacitor, which is late, round, and
/// still charged when the next accent comes.
///
/// Resistors in units of 100k, 1 is the peak of the envelope.
#[derive(Default)]
struct AccentSweep {
    charge: f64,
    step: f64,
    octaves: f64,
}

impl AccentSweep {
    const DIODE: f64 = 0.1;

    fn set(&mut self, speed: usize, on: bool, rate: f64) {
        let micro_farads = [3.0, 1.0, 0.33][speed];
        self.step = 1.0 / (0.1 * micro_farads * rate);
        self.octaves = if on { [4.6, 3.2, 2.6][speed] } else { 0.0 };
    }

    fn tick(&mut self, envelope: f64, reso: f64) -> f64 {
        let to_diode = 1.0 / (0.47 + reso);
        let to_charge = 1.0 / (1.0 - reso).max(0.02);
        let resting = self.charge * to_charge / (to_charge + 1.0);
        let source = envelope - Self::DIODE;
        let wiper = if source > resting {
            (source * to_diode + self.charge * to_charge) / (to_diode + to_charge + 1.0)
        } else {
            resting
        };
        self.charge += (wiper - self.charge) * to_charge * self.step;
        wiper * self.octaves
    }
}

/// First order high pass.
struct HighPass {
    g: f64,
    low: f64,
}

impl HighPass {
    fn new(hz: f64, rate: f64) -> Self {
        HighPass { g: one_pole(hz, rate), low: 0.0 }
    }

    fn run(&mut self, x: f64) -> f64 {
        self.low += (x - self.low) * self.g;
        x - self.low
    }
}

/// Four capacitors between two rows of diodes. Each stage loads the one before, which spreads the
/// poles and gives the filter its shallow knee.
struct Ladder {
    rate: f64,
    s: [f64; 4],
    /// State and gain of the high pass in the feedback path
    low: f64,
    high_pass: f64,
}

impl Ladder {
    fn new(rate: f64) -> Self {
        let g = (TAU * FEEDBACK_HIGH_PASS_HZ / rate / 2.0).tan();
        Ladder { rate, s: [0.0; 4], low: 0.0, high_pass: 1.0 / (1.0 + g) }
    }

    /// Solves the feedback loop for this sample instead of using the last output.
    fn run(&mut self, input: f64, cutoff: f64, feedback: f64) -> f64 {
        // The coupled stages resonate at the square root of two times their own frequency
        let g = (PI * cutoff / self.rate).tan() / SQRT_2;
        let [s1, s2, s3, s4] = self.s;

        // Every stage as offset plus gain times the stage before, from the last to the first
        let b4 = g / (1.0 + 2.0 * g);
        let a4 = s4 * b4 / g;
        let b3 = g / (1.0 + 2.0 * g - g * b4);
        let a3 = (s3 + g * a4) * b3 / g;
        let b2 = g / (1.0 + 2.0 * g - g * b3);
        let a2 = (s2 + g * a3) * b2 / g;
        let b1 = 2.0 * g / (1.0 + 2.0 * g - 2.0 * g * b2);
        let a1 = (s1 + 2.0 * g * a2) * b1 / (2.0 * g);

        let gain = b1 * b2 * b3 * b4;
        let state = a4 + b4 * (a3 + b3 * (a2 + b2 * a1));
        let back = feedback * self.high_pass;
        let estimate = (gain * (input + back * self.low) + state) / (1.0 + gain * back);

        let u = (input - back * (estimate - self.low)).tanh();
        let y1 = a1 + b1 * u;
        let y2 = a2 + b2 * y1;
        let y3 = a3 + b3 * y2;
        let y4 = a4 + b4 * y3;
        self.s = [2.0 * y1 - s1, 2.0 * y2 - s2, 2.0 * y3 - s3, 2.0 * y4 - s4];
        self.low += 2.0 * (1.0 - self.high_pass) * (y4 - self.low);
        y4
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::tests::{level, rms};

    const RATE: f64 = 48000.0;
    const STEP: usize = 6000;

    fn bass(settings: &[(usize, i32)]) -> Bass {
        let mut knobs = start_values();
        for (control, value) in settings {
            knobs[*control] = *value;
        }
        let mut bass = Bass::new(RATE);
        bass.set(&knobs);
        bass
    }

    fn play(bass: &mut Bass, samples: usize) -> Vec<f64> {
        (0..samples).map(|_| bass.tick()).collect()
    }

    /// How far each accent in a row charges the capacitor.
    fn sweeps(reso: i32, notes: usize) -> Vec<f64> {
        let mut b = bass(&[(RESO, reso)]);
        let mut peaks = vec![];
        for _ in 0..notes {
            b.note_on(65.4, 0, true, false);
            let peak = (0..STEP).map(|_| {
                b.tick();
                b.sweep.charge
            });
            peaks.push(peak.fold(0.0, f64::max));
        }
        peaks
    }

    /// Gain of the ladder at a frequency, for a signal too small to saturate it.
    fn ladder_gain(cutoff: f64, feedback: f64, hz: f64) -> f64 {
        let mut ladder = Ladder::new(RATE * 2.0);
        let out: Vec<f64> = (0..96000)
            .map(|i| ladder.run(1e-4 * (TAU * hz * i as f64 / RATE / 2.0).sin(), cutoff, feedback))
            .collect();
        rms(&out[48000..]) / 1e-4 * SQRT_2
    }

    #[test]
    fn ladder_falls_like_a_diode_ladder() {
        let octave =
            |hz: f64| 20.0 * (ladder_gain(1000.0, 0.0, hz) / ladder_gain(1000.0, 0.0, hz * 2.0)).log10();
        assert!((15.0..18.5).contains(&octave(1500.0)), "{}", octave(1500.0));
        assert!((19.5..24.0).contains(&octave(4000.0)), "{}", octave(4000.0));
    }

    #[test]
    fn resonance_sits_at_the_cutoff_and_spares_low_notes() {
        let peak = |cutoff: f64| ladder_gain(cutoff, 0.98 * FULL_FEEDBACK, cutoff * 1.02);
        let bottom = |cutoff: f64| ladder_gain(cutoff, 0.98 * FULL_FEEDBACK, cutoff / 5.0);
        let rise = |cutoff: f64| 20.0 * (peak(cutoff) / bottom(cutoff)).log10();
        assert!((14.0..26.0).contains(&rise(2000.0)), "{}", rise(2000.0));
        assert!(rise(2000.0) > rise(500.0) + 6.0);
        assert!(peak(2000.0) > 1.5 * ladder_gain(2000.0, 0.98 * FULL_FEEDBACK, 1500.0));
    }

    #[test]
    fn filter_whistles_alone_unless_switched_to_plain() {
        let ring = |switch: i32| {
            let mut b = bass(&[
                (ACCENT_SWEEP, switch),
                (RESO, 99),
                (DRIVE, 0),
                (CUTOFF, 80),
                (ENVELOPE, 0),
                (DECAY, 99),
            ]);
            b.note_on(65.4, 0, false, false);
            play(&mut b, RATE as usize);
            rms(&play(&mut b, STEP))
        };
        assert!(ring(1) > 1e-2, "{}", ring(1));
        assert!(ring(2) < 1e-4, "{}", ring(2));
    }

    #[test]
    fn accents_in_a_row_climb_with_resonance_up() {
        let up = sweeps(92, 4);
        // Nearly full after the third
        assert!(up[1] > up[0] * 1.2 && up[2] > up[1] * 1.02 && up[3] >= up[2], "{up:?}");
    }

    #[test]
    fn reso_makes_the_accent_late() {
        let latest = |reso: f64| {
            let mut sweep = AccentSweep::default();
            sweep.set(1, true, RATE);
            let wiper: Vec<f64> =
                (0..STEP).map(|i| sweep.tick((-(i as f64) / RATE / 0.2).exp(), reso)).collect();
            (0..STEP).max_by(|a, b| wiper[*a].total_cmp(&wiper[*b])).unwrap()
        };
        assert!(latest(0.1) < 200);
        assert!(latest(1.0) > 2000);
    }

    #[test]
    fn accent_is_louder_even_on_a_slid_note() {
        let slid = |accent: bool| {
            let mut b = bass(&[]);
            b.note_on(65.4, 0, false, false);
            play(&mut b, STEP);
            b.note_on(98.0, 7, accent, true);
            rms(&play(&mut b, STEP / 2))
        };
        assert!(slid(true) > slid(false) * 1.3, "{} {}", slid(true), slid(false));

        let struck = |accent: bool| {
            let mut b = bass(&[]);
            b.note_on(65.4, 0, accent, false);
            rms(&play(&mut b, STEP / 4))
        };
        let louder = 20.0 * (struck(true) / struck(false)).log10();
        assert!((7.0..12.0).contains(&louder), "{louder}");
    }

    #[test]
    fn slide_takes_about_sixty_milliseconds_for_any_interval() {
        for ratio in [0.5_f64, 1.5, 2.0, 4.0] {
            let mut b = bass(&[(SLIDE, 0)]);
            b.note_on(65.4, 0, false, false);
            b.note_on(65.4 * ratio, 0, false, true);
            play(&mut b, (0.06 * RATE) as usize);
            let done = (b.freq / 65.4).log2() / ratio.log2();
            assert!((0.88..0.97).contains(&done), "{done}");
        }
    }

    #[test]
    fn a_slide_from_a_note_that_ended_strikes() {
        let mut b = bass(&[]);
        b.note_on(65.4, 0, false, false);
        play(&mut b, STEP);
        b.note_off();
        play(&mut b, STEP);
        b.note_on(98.0, 7, false, true);
        assert_eq!(b.freq, 98.0);
        assert!(rms(&play(&mut b, STEP / 2)) > 0.02);
    }

    #[test]
    fn turning_a_knob_does_not_step_the_filter() {
        let mut b = bass(&[(CUTOFF, 40)]);
        play(&mut b, 100);
        let mut knobs = start_values();
        knobs[CUTOFF] = 41;
        b.set(&knobs);
        let mut last = b.knobs.now.base;
        for _ in 0..STEP {
            b.tick();
            assert!((b.knobs.now.base - last).abs() * 1200.0 < 1.0);
            last = b.knobs.now.base;
        }
        assert!((last - b.knobs.target.base).abs() < 1e-6);
    }

    #[test]
    fn a_locked_knob_does_not_bleed_into_the_next_note() {
        let start = |before: i32| {
            let mut b = bass(&[(CUTOFF, before)]);
            b.note_on(65.4, 0, false, false);
            play(&mut b, STEP);
            b.note_off();
            play(&mut b, STEP);
            let mut knobs = start_values();
            knobs[CUTOFF] = 5;
            b.set(&knobs);
            b.note_on(65.4, 0, false, false);
            play(&mut b, 240).windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f64::max)
        };
        // It would be ten times as much. The rest is the filter ringing down
        assert!(start(95) < 0.02, "{} {}", start(95), start(5));
    }

    #[test]
    fn default_note_chirps() {
        // The whistle has to stand far above the harmonics next to it while it falls
        let mut b = bass(&[]);
        b.note_on(65.4, 0, false, false);
        play(&mut b, 2400);
        let sound = play(&mut b, 2048);
        let spectrum: Vec<f64> = (0..200).map(|i| level(&sound, 1000.0 + 20.0 * i as f64, RATE)).collect();
        let peak = spectrum.iter().copied().fold(0.0, f64::max);
        let mut sorted = spectrum.clone();
        sorted.sort_by(f64::total_cmp);
        assert!(peak > 15.0 * sorted[100], "{}", peak / sorted[100]);
    }

    #[test]
    fn high_notes_do_not_fold_back() {
        let mut b = bass(&[(CUTOFF, 99), (RESO, 0), (ENVELOPE, 0), (TRACKING, 0), (DECAY, 99)]);
        // A whole number of periods, so the harmonics leave nothing in between
        let hz = 500.0;
        b.note_on(hz, 0, false, false);
        play(&mut b, STEP);
        let sound = play(&mut b, RATE as usize);
        let tone = level(&sound, hz, RATE);
        for i in 1..40 {
            let between = level(&sound, hz * i as f64 + 170.0, RATE);
            assert!(between < tone * 1e-3, "{} at {}", between / tone, hz * i as f64 + 170.0);
        }
    }
}
