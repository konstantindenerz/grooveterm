//! One voice: saw or square into a diode ladder with feedback, four times oversampled.
//!
//! Times and ranges follow the TB-303 and its Devil Fish modification. The shape of the square,
//! the coupled ladder and the high pass in its feedback path come from Open303.

use super::{HalfBand, Noise, blep, one_pole, square};
use crate::controls::*;
use std::f64::consts::{LN_2, PI, SQRT_2, TAU};

/// Feedback at which the ladder starts to whistle
const FULL_FEEDBACK: f64 = 17.0;
/// Takes the feedback out of the low notes and keeps their bottom end
const FEEDBACK_HIGH_PASS_HZ: f64 = 50.0;
const COUPLING_HZ: [f64; 2] = [44.5, 24.2];

/// Resting cutoff in octaves above 1 Hz at both ends of the knob. Even in between, so a sweep feels the
/// same all the way
const CUTOFF_OCTAVES: [f64; 2] = [6.64, 12.24];
const ENVELOPE_OCTAVES: f64 = 5.5;
/// Feedback with the knob at 0, 1/2, 3/4 and at the end, 1 starts to whistle high up. Low cutoffs need
/// more. The middle two are fitted to recordings of an x0xb0x
const RESO_FEEDBACK: [f64; 4] = [0.0, 0.4, 0.66, 1.04];
/// End of the curve above on the plain machine
const PLAIN_FEEDBACK: f64 = 0.93;
/// DRIVE at which nothing reaches the ladder, in octaves
const SILENT: f64 = -20.0;

/// Oscillator level that leaves the ladder nearly linear
const NORMAL_DRIVE: f64 = 0.15;
/// Samples calculated for each one played. High DRIVE folds back with less
const OVERSAMPLING: usize = 4;
/// Seconds a new note takes to replace what is left of the one before
const HANDOVER: f64 = 0.002;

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
    makeup: f64,
    coupling: [HighPass; 2],
    out: f64,
    mufflers: [Muffler; 3],
    /// Last output, and what a new note still has to hide of it
    last: f64,
    tail: f64,
    decimators: [HalfBand; 2],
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
    /// Level into the ladder in octaves above normal
    drive: f64,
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
        let Settings { base, octaves, reso, reso_knob, drive, accent, tracking, fm, volume } = &mut self.now;
        let to = &self.target;
        for (now, to) in [
            (base, to.base),
            (octaves, to.octaves),
            (reso, to.reso),
            (reso_knob, to.reso_knob),
            (drive, to.drive),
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
    tail_fall: f64,
}

fn saw(p: f64, d: f64) -> f64 {
    2.0 * p - 1.0 - blep(p, d)
}

/// The square is an overdriven saw: one hard edge, one soft one, and not quite symmetrical.
fn shaped_square(p: f64, d: f64) -> f64 {
    (69.98 * (2.0 * p - 1.0) + 4.37).tanh() - blep(p, d)
}

/// Value of a curve that runs straight between the positions 0, 1/2, 3/4 and 1 of a knob.
fn through(curve: [f64; 4], k: f64) -> f64 {
    let (i, part) = match k {
        k if k < 0.5 => (0, k * 2.0),
        k if k < 0.75 => (1, k * 4.0 - 2.0),
        _ => (2, k * 4.0 - 3.0),
    };
    curve[i] + (curve[i + 1] - curve[i]) * part
}

/// DRIVE is normal in the middle. Below it the level fades to nothing, above it grows by the 66.6
/// times of the Devil Fish.
fn drive_octaves(k: f64) -> f64 {
    let normal = 50.0 / 99.0;
    match k {
        k if k <= 0.0 => SILENT,
        k if k < normal => 2.0 * (k / normal).log2(),
        k => (66.6 * k.powf(6.15)).log2().max(0.0),
    }
}

/// Position that sounds like the given one did when RESO and DRIVE had their first curves. For
/// sessions from that time.
pub fn from_first_curves(control: usize, value: i32) -> i32 {
    let k = value as f64 / 99.0;
    let (before, now): (f64, fn(f64) -> f64) = match control {
        RESO => (1.01 * (1.0 - (-3.0 * k).exp()) / (1.0 - (-3f64).exp()), |k| through(RESO_FEEDBACK, k)),
        DRIVE if value > 0 => ((66.6 * k.powf(6.15)).log2(), drive_octaves),
        _ => return value,
    };
    let off = |v: i32| (now(v as f64 / 99.0) - before).abs();
    (0..=99).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(value)
}

/// Keeps the output about as loud when more goes into the ladder.
fn makeup(drive: f64) -> f64 {
    1.0 / NORMAL_DRIVE / (0.5 * drive.max(0.0)).exp2()
}

impl Bass {
    pub fn new(sample_rate: f64) -> Self {
        let rate = sample_rate * OVERSAMPLING as f64;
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
            makeup: 1.0 / NORMAL_DRIVE,
            coupling: COUPLING_HZ.map(|hz| HighPass::new(hz, rate)),
            out: 0.0,
            mufflers: [
                Muffler::new(2.5, 1.6, 5000.0, rate),
                Muffler::new(6.0, 2.2, 2200.0, rate),
                Muffler::new(45.0, 1.7, 5200.0, rate).pedal(),
            ],
            last: 0.0,
            tail: 0.0,
            decimators: [HalfBand::new(), HalfBand::new()],
            noise: Noise::new(0x303),
        }
    }

    pub fn set(&mut self, knobs: &Knobs) {
        let k = |i: usize| knobs[i] as f64 / 99.0;
        let fall = |seconds: f64| (-1.0 / (seconds * self.rate)).exp();
        let rise = |seconds: f64| 1.0 - fall(seconds);
        let octaves = ENVELOPE_OCTAVES * k(ENVELOPE);
        let [lowest, highest] = CUTOFF_OCTAVES;
        // The last position is the plain machine, the other two let the filter whistle
        let mut feedback = RESO_FEEDBACK;
        if knobs[ACCENT_SWEEP] == 2 {
            feedback[3] = PLAIN_FEEDBACK;
        }
        self.knobs.target = Settings {
            // The envelope also pulls the resting point down, as in the original circuit
            base: lowest + (highest - lowest) * k(CUTOFF) - 0.294 * octaves,
            octaves,
            reso: through(feedback, k(RESO)),
            reso_knob: k(RESO),
            drive: drive_octaves(k(DRIVE)),
            accent: k(ACCENT),
            tracking: k(TRACKING),
            fm: k(FILTER_FM).powi(2) * 14.0,
            volume: k(VOLUME).powi(2) * 1.1,
        };
        self.sweep.set(knobs[SWEEP_SPEED] as usize, knobs[ACCENT_SWEEP] > 0, self.rate / OVERSAMPLING as f64);
        for (i, muffler) in self.mufflers.iter_mut().enumerate() {
            muffler.on = knobs[MUFFLER] == i as i32 + 1;
        }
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
            tail_fall: fall(HANDOVER),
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
        self.tail = self.last;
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
        self.env *=
            (if self.accented { self.c.env_fall_accent } else { self.c.env_fall }).powi(OVERSAMPLING as i32);
        let accent = if self.accented { self.env * k.accent } else { 0.0 };
        let octaves = k.base
            + k.octaves * self.env
            + self.sweep.tick(accent, k.reso_knob)
            + k.tracking * self.semitone / 12.0;
        let cutoff = octaves.exp2();
        let level = if k.drive > SILENT { NORMAL_DRIVE * k.drive.exp2() } else { 0.0 };
        let makeup = makeup(k.drive);
        // What still rings in the ladder was made with the old DRIVE and keeps its loudness
        self.ladder.scale(self.makeup / makeup);
        self.makeup = makeup;
        // Costs a little resonance far up, so only where it is needed
        self.ladder.averaged = (0.5 * k.drive).clamp(0.0, 1.0);
        let (mut halves, mut whole) = ([0.0; 2], [0.0; 2]);
        for half in &mut halves {
            for y in &mut whole {
                *y = self.sub_tick(cutoff, accent, level, makeup);
            }
            *half = self.decimators[0].run(whole);
        }
        (self.decimators[1].run(halves) * k.volume).tanh()
    }

    fn sub_tick(&mut self, cutoff: f64, accent: f64, level: f64, makeup: f64) -> f64 {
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
        let wave = self.coupling[0].run(wave) * level + self.noise.next() * 2e-6;

        let fm = 1.0 + (k.fm * self.out).max(-0.9);
        let cutoff = (cutoff * fm).clamp(20.0, 18000_f64.min(0.45 * self.rate));
        // Wide open it would only whistle above everything else
        let reso = k.reso.min(1.1 - 0.08 * ((cutoff - 3000.0) / 7000.0).clamp(0.0, 1.0));
        let filtered = self.ladder.run(wave, cutoff, reso * FULL_FEEDBACK) * makeup * (1.0 + 3.0 * k.reso);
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

        let out = self.out;
        let dry = out * (1.0 - self.mufflers.iter().map(|m| m.mix).sum::<f64>());
        let muffled: f64 = self.mufflers.iter_mut().map(|m| m.run(out)).sum();
        self.tail *= c.tail_fall;
        self.last = dry + muffled + self.tail;
        self.last
    }
}

/// Clips softly and takes the top off. Fades in and out, so the switch does not click.
struct Muffler {
    gain: f64,
    level: f64,
    smooth: f64,
    low: f64,
    on: bool,
    mix: f64,
    speed: f64,
    /// Only a pedal has it: keeps the bottom out of the clipping, so the whistle gets the dirt
    thin: Option<HighPass>,
    /// The capacitor at its output takes away the rumble that clipping one side leaves
    out: HighPass,
    rate: f64,
}

impl Muffler {
    /// Clips one side earlier than the other
    const BIAS: f64 = 0.35;
    /// Clean bottom end that goes past the clipping
    const BOTTOM: f64 = 0.12;

    fn new(gain: f64, level: f64, hz: f64, rate: f64) -> Self {
        let speed = one_pole(40.0, rate);
        Muffler {
            gain,
            level,
            smooth: one_pole(hz, rate),
            low: 0.0,
            on: false,
            mix: 0.0,
            speed,
            thin: None,
            out: HighPass::new(110.0, rate),
            rate,
        }
    }

    fn pedal(mut self) -> Self {
        self.thin = Some(HighPass::new(500.0, self.rate));
        self
    }

    fn run(&mut self, x: f64) -> f64 {
        if !self.on && self.mix < 1e-5 {
            self.mix = 0.0;
            return 0.0;
        }
        self.mix += (self.on as i32 as f64 - self.mix) * self.speed;
        let (clipped, bottom) = match &mut self.thin {
            Some(thin) => {
                let high = thin.run(x);
                (
                    self.out.run((high * self.gain + Self::BIAS).tanh() - Self::BIAS.tanh()),
                    (x - high) * Self::BOTTOM,
                )
            }
            None => ((x * self.gain).tanh(), 0.0),
        };
        self.low += (clipped / self.level - self.low) * self.smooth;
        (self.low + bottom) * self.mix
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

/// Area under tanh.
fn log_cosh(v: f64) -> f64 {
    v.abs() + (-2.0 * v.abs()).exp().ln_1p() - LN_2
}

/// Four capacitors between two rows of diodes. Each stage loads the one before, which spreads the
/// poles and gives the filter its shallow knee.
struct Ladder {
    rate: f64,
    /// Cutoff of the last sample, and the gain that belongs to it
    cutoff: f64,
    g: f64,
    s: [f64; 4],
    /// State and gain of the high pass in the feedback path
    low: f64,
    high_pass: f64,
    /// Last input of the saturation, and how much of it is averaged over time
    v: f64,
    averaged: f64,
}

impl Ladder {
    fn new(rate: f64) -> Self {
        let high_pass = 1.0 / (1.0 + (TAU * FEEDBACK_HIGH_PASS_HZ / rate / 2.0).tan());
        Ladder { rate, cutoff: 0.0, g: 0.0, s: [0.0; 4], low: 0.0, high_pass, v: 0.0, averaged: 0.0 }
    }

    fn scale(&mut self, by: f64) {
        self.s = self.s.map(|s| s * by);
        self.low *= by;
    }

    /// Solves the feedback loop for this sample instead of using the last output.
    fn run(&mut self, input: f64, cutoff: f64, feedback: f64) -> f64 {
        // The coupled stages resonate at the square root of two times their own frequency
        if cutoff != self.cutoff {
            self.cutoff = cutoff;
            self.g = (PI * cutoff / self.rate).tan() / SQRT_2;
        }
        let g = self.g;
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

        let v = input - back * (estimate - self.low);
        let mut u = v.tanh();
        if self.averaged > 0.0 {
            // The mean between the last sample and this one. The edge of a loud saw is steeper than
            // the samples can tell, and would fold back
            let (area, dv) = (log_cosh(v), v - self.v);
            let mean = if dv.abs() > 1e-4 { (area - log_cosh(self.v)) / dv } else { u };
            u += self.averaged * (mean - u);
        }
        self.v = v;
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
        // The low mids of an x0xb0x need it at 200 Hz as well
        assert!(rise(200.0) > 6.0, "{}", rise(200.0));
        // Not on a bass note, where it would only boom
        assert!(rise(2000.0) > rise(100.0) + 10.0, "{} {}", rise(2000.0), rise(100.0));
        assert!(peak(2000.0) > 1.5 * ladder_gain(2000.0, 0.98 * FULL_FEEDBACK, 1500.0));
    }

    #[test]
    fn filter_whistles_alone_unless_switched_to_plain() {
        let ring = |switch: i32| {
            let mut b = bass(&[
                (ACCENT_SWEEP, switch),
                (RESO, 99),
                (DRIVE, 0),
                (CUTOFF, 94),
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

    /// Largest step between two samples, before and after something changes in a held dark note.
    fn steps(from: &[(usize, i32)], to: &[(usize, i32)], strike: bool) -> [f64; 3] {
        let dark = [(CUTOFF, 30), (RESO, 0), (ENVELOPE, 0), (DECAY, 99), (SOFT_ATTACK, 60)];
        let knobs = |extra: &[(usize, i32)]| {
            let mut knobs = start_values();
            for (control, value) in dark.iter().chain(extra) {
                knobs[*control] = *value;
            }
            knobs
        };
        let largest = |sound: Vec<f64>| sound.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f64::max);
        // Wherever in the period it happens
        let mut worst = [0.0_f64; 3];
        for at in 0..8 {
            let mut b = Bass::new(RATE);
            b.set(&knobs(from));
            b.note_on(65.4, 0, false, false);
            play(&mut b, STEP + at * 90);
            let before = largest(play(&mut b, 1500));
            b.set(&knobs(to));
            if strike {
                b.note_on(65.4, 0, false, false);
            }
            let change = largest(play(&mut b, 480));
            play(&mut b, STEP);
            let after = largest(play(&mut b, 1500));
            worst = [worst[0].max(before), worst[1].max(change), worst[2].max(after)];
        }
        worst
    }

    #[test]
    fn switches_and_locks_do_not_click() {
        for (control, from, to, strike) in [
            (MUFFLER, 0, 2, false),
            (MUFFLER, 2, 0, false),
            (MUFFLER, 1, 2, false),
            (MUFFLER, 0, 3, false),
            (MUFFLER, 3, 0, false),
            (DRIVE, 30, 99, false),
            (DRIVE, 99, 30, false),
            (DRIVE, 99, 30, true),
            (DRIVE, 30, 99, true),
        ] {
            let [before, change, after] = steps(&[(control, from)], &[(control, to)], strike);
            let steady = before.max(after);
            assert!(change < 2.0 * steady, "{control} {from} to {to}, {strike}: {change} not {steady}");
        }
    }

    #[test]
    fn the_pedal_is_dirty_but_not_much_louder_and_falls_silent() {
        let sound = |muffler: i32| {
            let mut b = bass(&[(MUFFLER, muffler), (CUTOFF, 40)]);
            b.note_on(77.8, 0, true, false);
            let note = play(&mut b, STEP * 2);
            b.note_off();
            play(&mut b, STEP * 2);
            (rms(&note), rms(&play(&mut b, STEP)))
        };
        let ((clean, _), (dirty, rest)) = (sound(0), sound(3));
        let louder = 20.0 * (dirty / clean).log10();
        assert!(louder.abs() < 6.0, "{louder} dB");
        assert!(rest < 1e-3, "{rest}");
    }

    #[test]
    fn drive_is_heard_from_the_bottom_up() {
        let loud = |drive: i32| {
            // Without the filter whistling along
            let mut b = bass(&[(DRIVE, drive), (RESO, 50)]);
            b.note_on(65.4, 0, false, false);
            20.0 * rms(&play(&mut b, STEP)).log10()
        };
        assert!(loud(0) < -100.0, "{}", loud(0));
        assert!(loud(10) > loud(50) - 32.0, "{} {}", loud(10), loud(50));
        assert!(loud(30) > loud(50) - 12.0, "{} {}", loud(30), loud(50));
    }

    #[test]
    fn old_positions_find_their_sound_again() {
        for value in 0..100 {
            let k = value as f64 / 99.0;
            let before = 1.01 * (1.0 - (-3.0 * k).exp()) / (1.0 - (-3f64).exp());
            let now = through(RESO_FEEDBACK, from_first_curves(RESO, value) as f64 / 99.0);
            assert!((now - before).abs() < 0.01, "reso {value} moved from {before} to {now}");
        }
        assert_eq!((from_first_curves(DRIVE, 0), from_first_curves(DRIVE, 50)), (0, 50));
        assert_eq!(from_first_curves(VOLUME, 33), 33);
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

    /// What lies between the harmonics of a loud note, in dB below it.
    fn folded(drive: i32) -> f64 {
        let mut b = bass(&[
            (DRIVE, drive),
            (CUTOFF, 99),
            (RESO, 50),
            (ENVELOPE, 0),
            (TRACKING, 0),
            (DECAY, 99),
            (VOLUME, 30),
        ]);
        let hz = 523.0;
        b.note_on(hz, 0, false, false);
        play(&mut b, STEP);
        let sound = play(&mut b, RATE as usize);
        // Where the harmonics above half the sample rate land
        let mirrored = (46..400).map(|n| {
            let hz = n as f64 * hz % RATE;
            hz.min(RATE - hz)
        });
        let between = mirrored.filter(|f| *f < 16000.0 && (f % hz).min(hz - f % hz) > 8.0);
        let loudest = between.map(|f| level(&sound, f, RATE)).fold(0.0, f64::max);
        20.0 * (loudest / level(&sound, hz, RATE)).log10()
    }

    #[test]
    fn high_notes_do_not_fold_back() {
        assert!(folded(50) < -75.0, "{}", folded(50));
        assert!(folded(99) < -60.0, "{}", folded(99));
    }

    #[test]
    fn random_playing_stays_in_range_at_any_sample_rate() {
        let mut dice = Noise::new(7);
        let mut roll = |n: i32| ((dice.next() * 0.5 + 0.5) * n as f64) as i32;
        for rate in [8000.0, 22050.0, 44100.0, 48000.0, 96000.0, 192000.0] {
            let mut b = Bass::new(rate);
            for _ in 0..60 {
                b.set(&std::array::from_fn(|i| {
                    let c = &CONTROLS[i];
                    // Often at one of the ends
                    match roll(4) {
                        0 => c.min,
                        1 => c.max,
                        _ => c.min + roll(c.max - c.min + 1),
                    }
                }));
                match roll(5) {
                    0 => b.note_off(),
                    n => {
                        let semitone = roll(61) - 24;
                        b.note_on(65.4 * (semitone as f64 / 12.0).exp2(), semitone, n == 1, n == 2);
                    }
                }
                for _ in 0..(rate * 0.03) as usize {
                    let y = b.tick();
                    assert!(y.is_finite() && y.abs() <= 1.0, "{y} at {rate} Hz");
                }
            }
        }
    }

    /// CUTOFF that rests closest to a frequency with ENVELOPE at 0.
    fn cutoff_at(hz: f64) -> i32 {
        let [lowest, highest] = CUTOFF_OCTAVES;
        let off = |v: i32| (lowest + (highest - lowest) * v as f64 / 99.0 - hz.log2()).abs();
        (0..=99).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap()
    }

    /// Height of the resonance in dB above the harmonics below a third of the cutoff. Measured on a
    /// held C with the fall of the saw taken out.
    fn resonance(hz: f64, reso: i32) -> f64 {
        let mut b = bass(&[(CUTOFF, cutoff_at(hz)), (RESO, reso), (ENVELOPE, 0), (TRACKING, 0), (DECAY, 99)]);
        b.note_on(65.4, 0, false, false);
        play(&mut b, RATE as usize);
        let sound = play(&mut b, RATE as usize);
        let harmonic = |n: usize| 20.0 * (n as f64 * level(&sound, 65.4 * n as f64, RATE)).log10();
        let count = |hz: f64| (hz / 65.4) as usize;
        let low: Vec<f64> = (1..=count((hz / 3.0).max(140.0))).map(harmonic).collect();
        let peak = (count(hz / 2.0) + 1..=count(hz * 2.0)).map(harmonic).fold(f64::MIN, f64::max);
        peak - low.iter().sum::<f64>() / low.len() as f64
    }

    /// Milliseconds until a slide has covered 90 % of the interval in pitch.
    fn slide_time(slide: i32) -> f64 {
        let mut b = bass(&[(SLIDE, slide)]);
        b.note_on(65.4, 0, false, false);
        b.note_on(130.8, 12, false, true);
        let samples = (0..RATE as usize).take_while(|_| {
            b.tick();
            (b.freq / 65.4).log2() < 0.9
        });
        samples.count() as f64 / RATE * 1000.0
    }

    /// The figures in docs/adr/0022 and 0026:
    /// `cargo test -p rack --release measure_the_bass -- --ignored --nocapture`
    #[test]
    #[ignore = "prints figures, checks nothing"]
    fn measure_the_bass() {
        for hz in [100.0, 200.0, 500.0, 1000.0, 2000.0] {
            let height = [50, 75, 92, 99].map(|reso| format!("{reso}: {:.1}", resonance(hz, reso)));
            println!("Resonance at {hz} Hz above the bass in dB, RESO {}", height.join("  "));
        }
        let start = |settings: &[(usize, i32)], accent: bool| {
            let mut b = bass(settings);
            b.note_on(65.4, 0, accent, false);
            20.0 * rms(&play(&mut b, STEP)).log10()
        };
        println!("Accent louder by {:.1} dB, start values, 125 ms", start(&[], true) - start(&[], false));
        for slide in [0, start_values()[SLIDE], 50, 99] {
            println!("SLIDE {slide}: 90 % of the pitch after {:.0} ms", slide_time(slide));
        }
        let quiet = start(&[(RESO, 0)], false);
        for reso in [10, 25, 50, 75, 92, 99] {
            println!("RESO {reso}: {:+.1} dB against RESO 0", start(&[(RESO, reso)], false) - quiet);
        }
        let normal = start(&[], false);
        for drive in [10, 20, 30, 40, 60, 80, 99] {
            println!("DRIVE {drive}: {:+.1} dB against 50", start(&[(DRIVE, drive)], false) - normal);
        }
        for drive in [50, 80, 90, 99] {
            println!("DRIVE {drive}: folds back at {:.0} dB", folded(drive));
        }
    }
}
