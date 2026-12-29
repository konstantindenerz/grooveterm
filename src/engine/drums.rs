//! Eight drum voices: ringing sines for the skins, six squares for the metal, filtered noise.

use super::{Noise, one_pole};
use crate::controls::*;
use std::f64::consts::{PI, TAU};

const BD: usize = 1;
const SD: usize = 2;
const LT: usize = 3;
const HT: usize = 4;
const CY: usize = 5;
const CP: usize = 6;
const OH: usize = 7;
const CH: usize = 8;

const METAL_HZ: [f64; 6] = [245.0, 306.0, 365.0, 415.0, 437.0, 619.0];

#[derive(Clone, Copy)]
struct Hit {
    /// Seconds since the hit
    t: f64,
    gain: f64,
    phase: f64,
}

pub struct Drums {
    rate: f64,
    c: Coefs,
    hits: [Hit; 9],
    metal: [f64; 6],
    /// Closes the open hat when the closed one plays
    choke: f64,
    snare_hp: Filter,
    clap_bp: Filter,
    metal_hp: [Filter; 2],
    cymbal_bp: Filter,
    tone: f64,
    noise: Noise,
}

#[derive(Default)]
struct Coefs {
    levels: [f64; 5],
    accent: f64,
    bd_hz: f64,
    bd_decay: f64,
    snappy: f64,
    tom_ratio: f64,
    hat_length: f64,
    distortion: Option<(f64, f64, f64)>,
    volume: f64,
}

/// Two pole state variable filter with fixed settings.
struct Filter {
    g: f64,
    damp: f64,
    s: [f64; 2],
}

impl Filter {
    fn new(hz: f64, q: f64, rate: f64) -> Self {
        Filter { g: (PI * hz / rate).tan(), damp: 1.0 / q, s: [0.0; 2] }
    }

    fn run(&mut self, x: f64) -> (f64, f64) {
        let a = 1.0 / (1.0 + self.g * (self.g + self.damp));
        let band = a * (self.s[0] + self.g * (x - self.s[1]));
        let low = self.s[1] + self.g * band;
        self.s = [2.0 * band - self.s[0], 2.0 * low - self.s[1]];
        (band * self.damp, x - band * self.damp - low)
    }

    fn band(&mut self, x: f64) -> f64 {
        self.run(x).0
    }

    fn high(&mut self, x: f64) -> f64 {
        self.run(x).1
    }
}

fn fall(t: f64, seconds: f64) -> f64 {
    (-t / seconds).exp()
}

fn sine(phase: f64) -> f64 {
    (TAU * phase).sin()
}

impl Drums {
    pub fn new(rate: f64) -> Self {
        Drums {
            rate,
            c: Coefs::default(),
            hits: [Hit { t: 9.0, gain: 0.0, phase: 0.0 }; 9],
            metal: [0.0; 6],
            choke: 1.0,
            snare_hp: Filter::new(2600.0, 0.7, rate),
            clap_bp: Filter::new(1150.0, 1.6, rate),
            metal_hp: [Filter::new(7200.0, 1.1, rate), Filter::new(7800.0, 0.8, rate)],
            cymbal_bp: Filter::new(3600.0, 0.9, rate),
            tone: 0.0,
            noise: Noise::new(0x606),
        }
    }

    pub fn set(&mut self, knobs: &Knobs) {
        let k = |i: usize| knobs[i] as f64 / 99.0;
        self.c = Coefs {
            levels: [BD_LEVEL, SD_LEVEL, TOM_LEVEL, CYMBAL_LEVEL, HAT_LEVEL].map(|i| k(i).powf(1.6)),
            accent: 1.0 + k(DRUM_ACCENT) * 1.1,
            bd_hz: 44.0 * (k(BD_TUNE) * 1.1).exp2(),
            bd_decay: 0.045 * (k(BD_DECAY) * 3.6).exp2(),
            snappy: 0.25 + k(SNAPPY) * 1.5,
            tom_ratio: ((k(TOM_TUNE) - 0.45) * 1.2).exp2(),
            hat_length: ((k(HAT_DECAY) - 0.38) * 2.4).exp2(),
            distortion: (knobs[DISTORTION] == 1).then(|| {
                let tone = one_pole(700.0 * (k(DIST_TONE) * 4.4).exp2(), self.rate);
                (1.0 + k(DIST_DRIVE).powi(2) * 40.0, tone, k(DIST_LEVEL) * 1.3)
            }),
            volume: k(DRUM_VOLUME).powi(2) * 1.5,
        };
    }

    pub fn hit(&mut self, voice: usize, accent: bool) {
        let gain = if accent { self.c.accent } else { 0.8 };
        self.hits[voice] = Hit { t: 0.0, gain, phase: 0.0 };
        if voice == OH {
            self.choke = 1.0;
        }
    }

    pub fn tick(&mut self) -> f64 {
        let noise = self.noise.next();
        let mut y = self.skins(noise) + self.clap(noise) + self.metals(noise);
        for h in &mut self.hits {
            h.t += 1.0 / self.rate;
        }
        if let Some((drive, tone, level)) = self.c.distortion {
            self.tone += ((y * drive).tanh() - self.tone) * tone;
            y = self.tone * level;
        }
        (y * self.c.volume).tanh()
    }

    fn skins(&mut self, noise: f64) -> f64 {
        let c = &self.c;
        let [bd, sd, toms, ..] = c.levels;
        let dt = 1.0 / self.rate;
        let mut y = 0.0;

        let h = &mut self.hits[BD];
        if h.t < 1.5 {
            h.phase += c.bd_hz * (1.0 + 1.6 * fall(h.t, 0.007)) * dt;
            let body = sine(h.phase) * fall(h.t, c.bd_decay);
            let knock = 0.3 * sine(h.phase * 2.0) * fall(h.t, c.bd_decay * 0.3);
            let click = 0.35 * noise * fall(h.t, 0.0012);
            y += 1.05 * bd * h.gain * (h.t * 2500.0).min(1.0) * (body + knock + click);
        }

        let h = &mut self.hits[SD];
        if h.t < 0.8 {
            h.phase += 185.0 * (1.0 + 0.5 * fall(h.t, 0.004)) * dt;
            let body = 0.6 * sine(h.phase) * fall(h.t, 0.045);
            let wires = 0.55 * c.snappy * self.snare_hp.high(noise) * fall(h.t, 0.07);
            y += sd * h.gain * (body + wires);
        }

        for (voice, hz) in [(LT, 118.0), (HT, 176.0)] {
            let h = &mut self.hits[voice];
            if h.t < 1.2 {
                h.phase += hz * c.tom_ratio * (1.0 + 0.35 * fall(h.t, 0.02)) * dt;
                let body = 0.75 * sine(h.phase) * fall(h.t, 0.13);
                let skin = 0.06 * noise * fall(h.t, 0.03);
                y += toms * h.gain * (h.t * 2000.0).min(1.0) * (body + skin);
            }
        }
        y
    }

    /// Three short bursts, then the room.
    fn clap(&mut self, noise: f64) -> f64 {
        let h = self.hits[CP];
        if h.t >= 0.8 {
            return 0.0;
        }
        let env = if h.t < 0.0315 { fall(h.t % 0.0105, 0.0035) } else { 0.75 * fall(h.t - 0.0315, 0.075) };
        2.1 * self.c.levels[3] * h.gain * env * self.clap_bp.band(noise)
    }

    fn metals(&mut self, noise: f64) -> f64 {
        let (cy, oh, ch) = (self.hits[CY], self.hits[OH], self.hits[CH]);
        if cy.t >= 3.0 && oh.t >= 1.5 && ch.t >= 0.5 {
            return 0.0;
        }
        let mut metal = 0.0;
        for (phase, hz) in self.metal.iter_mut().zip(METAL_HZ) {
            *phase = (*phase + 1.6 * hz / self.rate).fract();
            metal += if *phase < 0.5 { 1.0 } else { -1.0 };
        }
        metal /= METAL_HZ.len() as f64;

        let [first, second] = &mut self.metal_hp;
        let bright = second.high(first.high(metal + 0.12 * noise));
        if ch.t < oh.t {
            self.choke *= 0.9975;
        }
        let length = self.c.hat_length;
        let open = oh.gain * fall(oh.t, 0.17 * length) * self.choke;
        let closed = ch.gain * fall(ch.t, 0.024 * length);
        let ring = 0.5 * self.cymbal_bp.band(metal + 0.2 * noise) * fall(cy.t, 0.16);
        1.9 * self.c.levels[4] * bright * (open + closed)
            + 1.5 * self.c.levels[3] * cy.gain * (ring + 0.9 * bright * fall(cy.t, 0.5))
    }
}
