//! One voice: saw or square into a four pole ladder with feedback, twice oversampled.

use super::{Noise, one_pole};
use crate::controls::*;
use std::f64::consts::PI;

pub struct Bass {
    rate: f64,
    c: Coefs,
    phase: f64,
    sub_phase: f64,
    freq: f64,
    target: f64,
    semitone: f64,
    /// Filter envelope
    env: f64,
    amp: f64,
    attack: f64,
    gate: bool,
    accented: bool,
    sliding: bool,
    /// Charge of the accent capacitor
    sweep: f64,
    stages: [f64; 4],
    out: f64,
    muffled: f64,
    dc_in: f64,
    dc_out: f64,
    noise: Noise,
}

/// Knob positions turned into numbers the inner loop can use.
#[derive(Default)]
struct Coefs {
    reso: f64,
    octaves: f64,
    base: f64,
    drive: f64,
    env_fall: f64,
    env_fall_accent: f64,
    amp_fall: f64,
    release: f64,
    glide: f64,
    attack: f64,
    attack_accent: f64,
    sweep_rise: f64,
    sweep_fall: f64,
    sweep_octaves: f64,
    sweep_reso: f64,
    accent: f64,
    tracking: f64,
    fm: f64,
    square: bool,
    sub: Option<f64>,
    muffler: Option<(f64, f64, f64)>,
    volume: f64,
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

impl Bass {
    pub fn new(sample_rate: f64) -> Self {
        Bass {
            rate: sample_rate * 2.0,
            c: Coefs::default(),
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
            sweep: 0.0,
            // A tiny offset lets the filter start to whistle on its own
            stages: [1e-4, 0.0, 0.0, 0.0],
            out: 0.0,
            muffled: 0.0,
            dc_in: 0.0,
            dc_out: 0.0,
            noise: Noise::new(0x303),
        }
    }

    pub fn set(&mut self, knobs: &Knobs) {
        let k = |i: usize| knobs[i] as f64 / 99.0;
        let fall = |seconds: f64| (-1.0 / (seconds * self.rate)).exp();
        let rise = |seconds: f64| 1.0 - fall(seconds);
        let octaves = k(ENVELOPE) * 5.5;
        let speed = knobs[SWEEP_SPEED] as usize;
        let sweep = knobs[ACCENT_SWEEP] as usize;
        self.c = Coefs {
            reso: 4.12 * (1.0 - (1.0 - k(RESO)).powf(2.2)),
            octaves,
            // The envelope also pulls the resting point down a little, as in the original circuit
            base: 60.0 * (k(CUTOFF) * 6.4 - 0.15 * octaves).exp2(),
            drive: if knobs[DRIVE] > 0 { 0.15 * 66.6 * k(DRIVE).powf(6.15) } else { 0.0 },
            env_fall: fall(0.012 * 90f64.powf(k(NORMAL_DECAY))),
            env_fall_accent: fall(0.012 * 90f64.powf(k(ACCENT_DECAY))),
            amp_fall: if knobs[DECAY] >= 99 { 1.0 } else { fall(0.006 * 170f64.powf(k(DECAY))) },
            release: fall(0.004),
            glide: rise(0.02 * (1.0 + 4.0 * k(SLIDE))),
            attack: rise(0.0003 * 100f64.powf(k(SOFT_ATTACK))),
            attack_accent: rise(0.0006),
            sweep_rise: rise([0.05, 0.018, 0.005][speed]),
            sweep_fall: fall([0.3, 0.14, 0.06][speed]),
            sweep_octaves: [0.0, 1.7, 3.0][sweep],
            sweep_reso: [0.0, 0.12, 0.5][sweep],
            accent: k(ACCENT),
            tracking: k(TRACKING),
            fm: k(FILTER_FM).powi(2) * 14.0,
            square: knobs[WAVEFORM] == 1,
            sub: (knobs[SUB_OSC] > 0).then(|| 2f64.powi(4 - knobs[SUB_OSC])),
            muffler: match knobs[MUFFLER] {
                1 => Some((2.5, 1.6, one_pole(5000.0, self.rate))),
                2 => Some((6.0, 2.2, one_pole(2200.0, self.rate))),
                _ => None,
            },
            volume: k(VOLUME).powi(2) * 1.76,
        };
    }

    /// A slid note only moves the pitch, the envelopes keep running.
    pub fn note_on(&mut self, freq: f64, semitone: i32, accent: bool, slide: bool) {
        self.target = freq;
        self.semitone = semitone as f64;
        self.sliding = slide;
        if slide {
            return;
        }
        self.freq = freq;
        self.accented = accent;
        self.env = 1.0;
        self.amp = 1.0;
        self.attack = 0.0;
        self.gate = true;
    }

    pub fn note_off(&mut self) {
        self.gate = false;
    }

    pub fn tick(&mut self) -> f64 {
        let y = (self.half_tick() + self.half_tick()) * self.c.volume;
        self.dc_out = y - self.dc_in + 0.9985 * self.dc_out;
        self.dc_in = y;
        self.dc_out.tanh()
    }

    fn half_tick(&mut self) -> f64 {
        let c = &self.c;
        if self.sliding {
            self.freq += (self.target - self.freq) * c.glide;
        }
        let d = self.freq / self.rate;
        self.phase = (self.phase + d).fract();
        let mut wave =
            if c.square { 0.8 * square(self.phase, d) } else { 2.0 * self.phase - 1.0 - blep(self.phase, d) };
        if let Some(divide) = c.sub {
            let d = d / divide;
            self.sub_phase = (self.sub_phase + d).fract();
            wave = 0.7 * (wave + square(self.sub_phase, d));
        }

        self.env *= if self.accented { c.env_fall_accent } else { c.env_fall };
        // The capacitor charges from the envelope and drains slowly, so accents in a row climb
        let charge = if self.accented { self.env * c.accent } else { 0.0 };
        if charge > self.sweep {
            self.sweep += (charge * 1.5 - self.sweep) * c.sweep_rise;
        } else {
            self.sweep *= c.sweep_fall;
        }

        let octaves = c.octaves * self.env + c.sweep_octaves * self.sweep + c.tracking * self.semitone / 12.0;
        let fm = 1.0 + (c.fm * self.out).max(-0.9);
        let cutoff = (c.base * octaves.exp2() * fm).clamp(20.0, 16000.0);
        let filtered = self.ladder(wave, cutoff);

        let c = &self.c;
        if self.gate {
            self.amp *= c.amp_fall;
            let rise = if self.accented { c.attack_accent } else { c.attack };
            self.attack += (1.0 - self.attack) * rise;
        } else {
            self.attack *= c.release;
        }
        let punch = if self.accented { c.accent * (0.5 + 0.6 * self.env) } else { 0.0 };
        self.out = filtered * self.amp * self.attack * (0.75 + punch);

        match c.muffler {
            Some((gain, level, smooth)) => {
                self.muffled += ((self.out * gain).tanh() / level - self.muffled) * smooth;
                self.muffled
            }
            None => self.out,
        }
    }

    /// Solves the feedback loop for this sample instead of using the last output.
    fn ladder(&mut self, input: f64, cutoff: f64) -> f64 {
        let g = (PI * cutoff / self.rate).tan();
        let big_g = g / (1.0 + g);
        let h = 1.0 / (1.0 + g);
        let feedback = self.c.reso + self.c.sweep_reso * self.sweep;
        let x = input * self.c.drive * (1.0 + 0.25 * feedback);

        let s = &mut self.stages;
        let state = h * (((big_g * s[0] + s[1]) * big_g + s[2]) * big_g + s[3]);
        let g4 = big_g.powi(4);
        let estimate = (g4 * x + state) / (1.0 + feedback * g4);

        let mut u = (x - feedback * estimate).tanh() + self.noise.next() * 5e-6;
        let mut third = 0.0;
        for (i, stage) in s.iter_mut().enumerate() {
            let v = (u - *stage) * big_g;
            u = v + *stage;
            *stage = u + v;
            if i == 2 {
                third = u;
            }
        }
        // Between three and four poles, closer to the slope of a diode ladder
        0.65 * u + 0.35 * third
    }
}
