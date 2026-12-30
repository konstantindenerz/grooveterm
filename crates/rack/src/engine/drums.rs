//! Eight drum voices: ringing sines for the skins, six squares for the metal, filtered noise.
//!
//! Frequencies and filters follow from the component values in the TR-606 service notes, as worked
//! out in the 606 kit of Phosphor. Where the schematic leaves a time open it is chosen by hand.
//! The clap is not part of a 606.

use super::{HalfBand, Noise, one_pole, square};
use crate::controls::*;
use crate::song::{BD, CH, CP, CY, HT, LT, OH, SD};
use std::f64::consts::{PI, TAU};

/// Six Schmitt triggers with 330k to 560k and 10 to 15 nF
const METAL_HZ: [f64; 6] = [245.0, 306.0, 365.0, 415.0, 437.0, 619.0];
const METAL_BANDS_HZ: [f64; 2] = [3450.0, 7120.0];
const METAL_BAND_Q: f64 = 6.0;
/// Seconds until the closed hat has cut the open one to a third
const CHOKE: f64 = 0.0083;
/// Noise is as loud in the audible range at any sample rate if it is right at this one
const NOISE_RATE: f64 = 48000.0;

#[derive(Clone, Copy)]
struct Hit {
    /// Seconds since the hit
    t: f64,
    gain: f64,
    phase: f64,
    last: f64,
    /// What was left of the hit before. It fades, since cutting it off would click
    rest: f64,
}

impl Hit {
    fn ring(&mut self, hz: f64, seconds: f64, rate: f64) -> f64 {
        self.phase += hz / rate;
        self.last = sine(self.phase) * fall(self.t, seconds) + self.rest;
        self.rest *= fall(1.0 / rate, 0.002);
        self.last
    }
}

pub struct Drums {
    rate: f64,
    c: Coefs,
    mix: Mix,
    mix_target: Mix,
    smooth: f64,
    hits: [Hit; 9],
    metal: [f64; 6],
    /// Closes the open hat when the closed one plays
    choke: f64,
    kick_knock: Filter,
    snare_hp: Filter,
    tom_lp: Filter,
    clap_bp: Filter,
    metal_bands: [Filter; 2],
    hat_hp: Filter,
    cymbal_hp: [Filter; 2],
    shaper: Shaper,
    tone: f64,
    noise: Noise,
    noise_gain: f64,
}

#[derive(Default)]
struct Coefs {
    accent: f64,
    bd_hz: f64,
    bd_decay: f64,
    snappy: f64,
    tom_ratio: f64,
    hat_length: f64,
}

/// Settings that would click if they changed at once.
#[derive(Clone, Copy, Default)]
struct Mix {
    levels: [f64; 5],
    /// 0 is the plain sound, 1 the distorted one
    distortion: f64,
    drive: f64,
    tone: f64,
    dist_level: f64,
    volume: f64,
}

impl Mix {
    fn approach(&mut self, to: &Mix, speed: f64) {
        for (now, to) in self.levels.iter_mut().zip(to.levels) {
            *now += (to - *now) * speed;
        }
        self.distortion += (to.distortion - self.distortion) * speed;
        self.drive += (to.drive - self.drive) * speed;
        self.tone += (to.tone - self.tone) * speed;
        self.dist_level += (to.dist_level - self.dist_level) * speed;
        self.volume += (to.volume - self.volume) * speed;
    }
}

/// Two pole state variable filter with fixed settings.
struct Filter {
    g: f64,
    damp: f64,
    s: [f64; 2],
}

impl Filter {
    fn new(hz: f64, q: f64, rate: f64) -> Self {
        let hz = hz.min(0.45 * rate);
        Filter { g: (PI * hz / rate).tan(), damp: 1.0 / q, s: [0.0; 2] }
    }

    fn run(&mut self, x: f64) -> (f64, f64) {
        let a = 1.0 / (1.0 + self.g * (self.g + self.damp));
        let band = a * (self.s[0] + self.g * (x - self.s[1]));
        let low = self.s[1] + self.g * band;
        self.s = [2.0 * band - self.s[0], 2.0 * low - self.s[1]];
        (band * self.damp, x - band * self.damp - low)
    }

    fn low(&mut self, x: f64) -> f64 {
        let (band, high) = self.run(x);
        x - band - high
    }

    fn band(&mut self, x: f64) -> f64 {
        self.run(x).0
    }

    fn high(&mut self, x: f64) -> f64 {
        self.run(x).1
    }
}

/// Clips softly at four times the sample rate, so that the overtones do not fold back.
struct Shaper {
    up: [HalfBand; 2],
    down: [HalfBand; 2],
}

impl Shaper {
    fn new() -> Self {
        Shaper { up: [HalfBand::new(), HalfBand::new()], down: [HalfBand::new(), HalfBand::new()] }
    }

    fn run(&mut self, x: f64) -> f64 {
        let [first, second] = &mut self.up;
        let pair = first.double(x).map(|x| self.down[1].run(second.double(x).map(f64::tanh)));
        self.down[0].run(pair)
    }
}

impl HalfBand {
    /// The other way round: doubles the sample rate without adding mirror images.
    fn double(&mut self, x: f64) -> [f64; 2] {
        self.past[self.at] = x;
        self.at = (self.at + 1) % Self::LEN;
        let ago = |n: usize| self.past[(self.at + Self::LEN - 1 - n) % Self::LEN];
        let middle = Self::PAIRS - 1;
        let sides = self.taps.iter().enumerate().map(|(i, t)| t * (ago(middle - i) + ago(middle + 1 + i)));
        [2.0 * sides.sum::<f64>(), ago(middle)]
    }
}

fn fall(t: f64, seconds: f64) -> f64 {
    (-t / seconds).exp()
}

fn sine(phase: f64) -> f64 {
    (TAU * phase).sin()
}

/// Pitch in Hz and seconds until the bass drum has fallen to a third.
pub fn kick_shape(knobs: &Knobs) -> (f64, f64) {
    let k = |i: usize| knobs[i] as f64 / 99.0;
    // Left alone the resonator rings for 38 ms, a seventh of the way up
    (44.0 * (k(BD_TUNE) * 1.1).exp2(), 0.028 * (k(BD_DECAY) * 3.4).exp2())
}

impl Drums {
    pub fn new(rate: f64) -> Self {
        Drums {
            rate,
            c: Coefs::default(),
            mix: Mix::default(),
            mix_target: Mix::default(),
            smooth: one_pole(20.0, rate),
            hits: [Hit { t: 9.0, gain: 0.0, phase: 0.0, last: 0.0, rest: 0.0 }; 9],
            metal: [0.0; 6],
            choke: 1.0,
            kick_knock: Filter::new(192.0, 3.5, rate),
            snare_hp: Filter::new(1900.0, 0.7, rate),
            tom_lp: Filter::new(405.0, 0.7, rate),
            clap_bp: Filter::new(1150.0, 1.6, rate),
            metal_bands: METAL_BANDS_HZ.map(|hz| Filter::new(hz, METAL_BAND_Q, rate)),
            hat_hp: Filter::new(3600.0, 0.7, rate),
            cymbal_hp: [2200.0, 4100.0].map(|hz| Filter::new(hz, 0.7, rate)),
            shaper: Shaper::new(),
            tone: 0.0,
            noise: Noise::new(0x606),
            noise_gain: (rate / NOISE_RATE).sqrt(),
        }
    }

    pub fn set(&mut self, knobs: &Knobs) {
        let k = |i: usize| knobs[i] as f64 / 99.0;
        let (bd_hz, bd_decay) = kick_shape(knobs);
        self.c = Coefs {
            accent: 1.0 + k(DRUM_ACCENT) * 1.1,
            bd_hz,
            bd_decay,
            snappy: 0.25 + k(SNAPPY) * 1.5,
            tom_ratio: ((k(TOM_TUNE) - 0.45) * 1.2).exp2(),
            hat_length: ((k(HAT_DECAY) - 0.38) * 2.4).exp2(),
        };
        self.mix_target = Mix {
            levels: [BD_LEVEL, SD_LEVEL, TOM_LEVEL, CYMBAL_LEVEL, HAT_LEVEL].map(|i| k(i).powf(1.6)),
            distortion: knobs[DISTORTION] as f64,
            drive: 1.0 + k(DIST_DRIVE).powi(2) * 40.0,
            tone: one_pole(700.0 * (k(DIST_TONE) * 4.4).exp2(), self.rate),
            dist_level: k(DIST_LEVEL) * 1.3,
            volume: k(DRUM_VOLUME).powi(2) * 1.5,
        };
        if self.mix.drive == 0.0 {
            self.mix = self.mix_target;
        }
    }

    pub fn hit(&mut self, voice: usize, accent: bool) {
        let gain = if accent { self.c.accent } else { 0.8 };
        let before = self.hits[voice];
        let rest = before.last * before.gain / gain;
        self.hits[voice] = Hit { t: 0.0, gain, phase: 0.0, last: rest, rest };
        if voice == OH {
            self.choke = 1.0;
        }
    }

    pub fn tick(&mut self) -> f64 {
        self.mix.approach(&self.mix_target, self.smooth);
        let noise = self.noise.next() * self.noise_gain;
        let mut y = self.kick() + self.snare(noise) + self.toms() + self.clap(noise) + self.metals();
        for h in &mut self.hits {
            h.t += 1.0 / self.rate;
        }
        // Fades below what can be heard, then rests
        if self.mix.distortion > 1e-5 {
            self.tone += (self.shaper.run(y * self.mix.drive) - self.tone) * self.mix.tone;
            y += (self.tone * self.mix.dist_level - y) * self.mix.distortion;
        }
        (y * self.mix.volume).tanh()
    }

    /// A 60 Hz resonator into a second one, which adds the knock.
    fn kick(&mut self) -> f64 {
        let h = &mut self.hits[BD];
        if h.t >= 1.5 {
            return 0.0;
        }
        let hz = self.c.bd_hz * (1.0 + 0.55 * fall(h.t, 0.007));
        let pulse = 1.1 * fall(h.t, 0.0016);
        let body = h.ring(hz, self.c.bd_decay, self.rate);
        let knock = self.kick_knock.band(body + pulse);
        self.mix.levels[0] * h.gain * (body + 0.25 * pulse + 1.6 * knock)
    }

    /// One resonator at 358 Hz for the drum, noise for the wires.
    fn snare(&mut self, noise: f64) -> f64 {
        let h = &mut self.hits[SD];
        if h.t >= 0.8 {
            return 0.0;
        }
        h.phase += 358.0 * (1.0 + 0.1 * fall(h.t, 0.004)) / self.rate;
        let click = if h.t < 0.0004 { 0.35 } else { 0.0 };
        let body = 0.6 * (sine(h.phase) + click) * fall(h.t, 0.03);
        let wires = 0.55 * self.c.snappy * self.snare_hp.high(noise) * fall(h.t, 0.075);
        self.mix.levels[1] * h.gain * (body + wires)
    }

    /// An octave apart, behind one dark filter.
    fn toms(&mut self) -> f64 {
        let mut y = 0.0;
        for (voice, hz, seconds) in [(LT, 150.0, 0.113), (HT, 300.0, 0.083)] {
            let h = &mut self.hits[voice];
            if h.t < 1.2 {
                let hz = hz * self.c.tom_ratio * (1.0 + 0.22 * fall(h.t, 0.01));
                let knock = if h.t < 0.0015 { 0.5 } else { 0.0 };
                y += h.gain * (h.ring(hz, seconds, self.rate) + knock);
            }
        }
        0.8 * self.mix.levels[2] * self.tom_lp.low(y)
    }

    /// Three short bursts, then the room.
    fn clap(&mut self, noise: f64) -> f64 {
        let h = self.hits[CP];
        if h.t >= 0.8 {
            return 0.0;
        }
        let env = if h.t < 0.0315 { fall(h.t % 0.0105, 0.0035) } else { 0.75 * fall(h.t - 0.0315, 0.075) };
        2.1 * self.mix.levels[3] * h.gain * env * self.clap_bp.band(noise)
    }

    /// Hats and cymbal share the oscillators and both bands.
    fn metals(&mut self) -> f64 {
        let (cy, oh, ch) = (self.hits[CY], self.hits[OH], self.hits[CH]);
        if cy.t >= 3.0 && oh.t >= 1.5 && ch.t >= 0.5 {
            return 0.0;
        }
        let mut metal = 0.0;
        for (phase, hz) in self.metal.iter_mut().zip(METAL_HZ) {
            let step = hz / self.rate;
            *phase = (*phase + step).fract();
            metal += square(*phase, step);
        }
        let [low, high] = self.metal_bands.each_mut().map(|band| band.band(metal));

        if ch.t < oh.t {
            self.choke *= fall(1.0 / self.rate, CHOKE);
        }
        let length = self.c.hat_length;
        let open = oh.gain * fall(oh.t, 0.14 * length) * self.choke;
        let closed = ch.gain * fall(ch.t, 0.026 * length);
        let hats = self.hat_hp.high(0.5 * low + 0.92 * high) * (open + closed);

        let [body, strike] = &mut self.cymbal_hp;
        let cymbal = body.high(low * fall(cy.t, 0.35)) + 1.8 * strike.high(high * fall(cy.t, 0.11));
        1.6 * self.mix.levels[4] * hats + self.mix.levels[3] * cy.gain * cymbal
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::tests::{level, rms};

    const RATE: f64 = 48000.0;
    const RATES: [f64; 3] = [44100.0, 48000.0, 96000.0];

    fn kit(rate: f64) -> Drums {
        let mut drums = Drums::new(rate);
        drums.set(&start_values());
        drums
    }

    /// Voices hit at the same time.
    fn strike_at(rate: f64, voices: &[usize], seconds: f64) -> Vec<f64> {
        let mut drums = kit(rate);
        for voice in voices {
            drums.hit(*voice, false);
        }
        (0..(seconds * rate) as usize).map(|_| drums.tick()).collect()
    }

    fn strike(voice: usize, seconds: f64) -> Vec<f64> {
        strike_at(RATE, &[voice], seconds)
    }

    fn strongest(sound: &[f64], from: usize, to: usize) -> usize {
        let at = |hz: &usize| level(sound, *hz as f64, RATE);
        (from..to).max_by(|a, b| at(a).total_cmp(&at(b))).unwrap()
    }

    #[test]
    fn skins_are_tuned_like_the_circuit() {
        assert!((57..63).contains(&strongest(&strike(BD, 0.3)[2400..], 30, 400)));
        assert!((350..366).contains(&strongest(&strike(SD, 0.1), 250, 600)));
        let toms = [LT, HT].map(|v| strongest(&strike(v, 0.3)[1200..], 80, 500));
        assert!((146..154).contains(&toms[0]) && (292..308).contains(&toms[1]), "{toms:?}");
    }

    #[test]
    fn distortion_does_not_fold_back() {
        // The fifth overtone of 6100 Hz is above half the sample rate and would land on 17500 Hz
        let tone = |i: usize| 41.0 * (TAU * 6100.0 * i as f64 / RATE).sin();
        let mut shaper = Shaper::new();
        let smooth: Vec<f64> = (0..9600).map(|i| shaper.run(tone(i))).collect();
        let plain: Vec<f64> = (0..9600).map(|i| tone(i).tanh()).collect();
        let folded =
            |sound: &[f64]| 20.0 * (level(sound, 17500.0, RATE) / level(sound, 6100.0, RATE)).log10();
        assert!(folded(&plain) > -20.0);
        assert!(folded(&smooth) < -55.0, "{} dB", folded(&smooth));
    }

    #[test]
    fn switching_the_distortion_does_not_click() {
        let mut knobs = start_values();
        (knobs[DIST_DRIVE], knobs[DIST_LEVEL], knobs[DIST_TONE]) = (80, 99, 0);
        let largest_step = |before: i32, after: i32| {
            let mut knobs = knobs;
            let mut drums = kit(RATE);
            knobs[DISTORTION] = before;
            drums.set(&knobs);
            drums.hit(BD, false);
            let mut sound = vec![];
            for i in 0..4800 {
                if i == 1200 {
                    knobs[DISTORTION] = after;
                    drums.set(&knobs);
                }
                sound.push(drums.tick());
            }
            sound[1150..].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f64::max)
        };
        let steady = largest_step(0, 0).max(largest_step(1, 1));
        for (before, after) in [(0, 1), (1, 0)] {
            let switched = largest_step(before, after);
            assert!(switched < 1.5 * steady, "{switched} instead of {steady}");
        }
    }

    #[test]
    fn noise_is_as_loud_at_any_sample_rate() {
        for voice in [SD, CP] {
            let loud = RATES.map(|rate| {
                let sound = strike_at(rate, &[voice], 0.3);
                let bins = (1000..8000).step_by(5).map(|hz| level(&sound, hz as f64, rate).powi(2));
                10.0 * bins.sum::<f64>().log10()
            });
            assert!(loud.iter().all(|l| (l - loud[1]).abs() < 0.7), "voice {voice}: {loud:?} dB");
        }
    }

    #[test]
    fn the_open_hat_is_cut_as_fast_at_any_sample_rate() {
        for rate in RATES {
            let mut drums = kit(rate);
            drums.hit(OH, false);
            drums.tick();
            drums.hit(CH, false);
            (0..(CHOKE * rate) as usize).for_each(|_| _ = drums.tick());
            assert!((drums.choke - (-1f64).exp()).abs() < 0.01, "{rate} Hz: {}", drums.choke);
        }
    }

    #[test]
    fn metal_is_a_comb_in_two_bands() {
        let hat = strike(OH, 0.3);
        let energy = |from: usize, to: usize| -> f64 {
            (from..to).step_by(5).map(|hz| level(&hat, hz as f64, RATE).powi(2)).sum()
        };
        let all = energy(100, 20000);
        assert!(energy(2500, 12000) > 0.9 * all);
        assert!(energy(100, 1000) < 0.001 * all);
        // 245 Hz times 29 is a harmonic, between it and the next ones is little
        assert!(level(&hat, 7105.0, RATE) > 3.0 * level(&hat, 7140.0, RATE));
    }

    #[test]
    fn closed_hat_cuts_the_open_one() {
        let mut drums = Drums::new(RATE);
        drums.set(&start_values());
        drums.hit(OH, false);
        for _ in 0..2400 {
            drums.tick();
        }
        drums.hit(CH, false);
        let cut: Vec<f64> = (0..9600).map(|_| drums.tick()).collect();
        assert!(rms(&cut[7200..]) < 0.05 * rms(&strike(OH, 0.25)[9600..]));
    }
}
