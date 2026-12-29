use super::canvas::{Dot, Ink, Rgb, mix, rgb};
use super::theme::*;
use super::{Act, Panel, SECTIONS};
use crate::controls::{BD_DECAY, BD_TUNE, CONTROLS, CUTOFF, RESO, TUNE};
use crate::song::PATTERNS;

/// 4x4 Bayer matrix
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

fn dither(a: i32, b: i32, light: f32, dark: bool) -> bool {
    let limit = (BAYER[((b & 3) * 4 + (a & 3)) as usize] as f32 + 0.5) / 16.0;
    if dark { light > limit } else { light < limit }
}

const THREE: [&str; 10] =
    ["#####", "#####", "...##", "...##", ".####", ".####", "...##", "...##", "#####", "#####"];
const ZERO: [&str; 10] =
    ["#####", "#####", "##.##", "##.##", "##.##", "##.##", "##.##", "##.##", "#####", "#####"];
const SIX: [&str; 10] =
    ["#####", "#####", "##...", "##...", "#####", "#####", "##.##", "##.##", "#####", "#####"];

const SMILEY: [&str; 15] = [
    "......########......",
    "....###......###....",
    "...##..........##...",
    "..##............##..",
    ".##....##..##....##.",
    ".#.....##..##.....#.",
    "##.....##..##.....##",
    "##.....##..##.....##",
    "##................##",
    ".#..##........##..#.",
    ".##..##......##..##.",
    "..##..########..##..",
    "...##..........##...",
    "....###......###....",
    "......########......",
];

#[derive(Clone, Copy, PartialEq)]
pub enum Sprite {
    Bassline(Badge),
    Drums,
}

impl Sprite {
    /// Pixel of the 20 by 15 grid. `None` outside of the shape, `Some(false)` inside the outline
    fn pixel(self, x: usize, y: usize) -> Option<bool> {
        let outer = match self {
            Sprite::Bassline(Badge::Smiley) => {
                let row = SMILEY[y];
                if row.as_bytes()[x] == b'#' {
                    return Some(true);
                }
                return (row.find('#')? < x && x < row.rfind('#')?).then_some(false);
            }
            Sprite::Bassline(Badge::Digits) => THREE,
            Sprite::Drums => SIX,
        };
        let digits = [outer, ZERO, outer];
        let on = match y {
            1..=10 if x < 19 && x % 7 < 5 => digits[x / 7][y - 1].as_bytes()[x % 7] == b'#',
            12 | 13 => x < 19,
            _ => false,
        };
        on.then_some(true)
    }
}

impl Panel<'_> {
    pub fn strip(&mut self, y: i32, h: i32, w: i32) {
        for j in 0..h {
            let c = mix(self.t.hi, self.t.lo, j as f32 / h as f32);
            self.c.fill(0, y + j, w, 1, c);
        }
    }

    pub fn edge(&mut self, y: i32, w: i32) {
        let shadow = mix(self.t.lo, BLACK, 0.55);
        let light = mix(self.t.hi, WHITE, if self.t.dark { 0.16 } else { 0.5 });
        self.c.put(0, y, &"▀".repeat(w as usize), Ink::new(shadow).on(light));
    }

    pub fn led(&mut self, x: i32, y: i32, on: bool) {
        let c = if on { self.t.led } else { self.t.led_off };
        self.c.put(x, y, "●", Ink::new(c).bold());
    }

    pub fn tag(&mut self, x: i32, y: i32, section: usize) {
        let t = self.t;
        let on = self.app.focus == section;
        let number = Ink::new(if on { WHITE } else { t.hi }).on(if on { t.accent } else { t.ink });
        let name = SECTIONS[section % 10 + if section > 10 { 9 } else { 0 }];
        self.c.put(x, y, &format!(" {} ", section % 10), number.bold());
        self.c.put(x + 4, y, name, Ink::new(if on { t.ink } else { t.dim }).bold());
        self.hit(x, y, 5 + name.len() as i32, 1, Act::Focus(section));
    }

    pub fn sprite(&mut self, sprite: Sprite, x: i32, y: i32) {
        let smiley = sprite == Sprite::Bassline(Badge::Smiley);
        let face = (smiley && self.t.case == Case::Yellow).then_some(rgb(0xfff04a));
        let ink = if face.is_some() { BLACK } else { self.t.ink };
        self.c.pixels(x, y, 10, 5, |a, b| match sprite.pixel((a * 2.0) as usize, (b * 1.5) as usize)? {
            true => Some(ink),
            false => face,
        });
    }

    pub fn control(&mut self, i: usize) {
        if CONTROLS[i].is_switch() { self.switch(i) } else { self.knob(i) }
    }

    fn knob(&mut self, i: usize) {
        let t = self.t;
        let k = &CONTROLS[i];
        let (x, y, w) = (k.x, k.y, k.width());
        let value = self.app.song.knobs[i];
        let on = self.app.is_selected(i);
        let turn = (value - k.min) as f32 / (k.max - k.min) as f32;
        if t.look == Look::Blocks {
            self.shaded_knob(x, y, w, turn, on);
        } else {
            self.dotted_knob(x, y, w, turn, on);
        }

        let label = Ink::new(if on { WHITE } else { t.ink }).on(on.then_some(t.accent));
        self.c.center(x, w, y - 1, k.name, label.bold());
        let text = if i == TUNE && value != 0 { format!("{value:+}") } else { format!("{value:02}") };
        let ink = if t.look == Look::Blocks {
            Ink::new(t.number).on(mix(t.cap, t.cap_shade, 0.4))
        } else {
            Ink::new(if t.dark { WHITE } else { t.ink })
        };
        self.c.put(x + w / 2 - (text.len() as i32 + 1) / 2, y + 2, &text, ink.bold());
        self.hit(x, y - 1, w, 6, Act::Knob(i));
    }

    fn shaded_knob(&mut self, x: i32, y: i32, w: i32, turn: f32, on: bool) {
        let t = self.t;
        let (sin, cos) = (135.0 + turn * 270.0).to_radians().sin_cos();
        let size = w as f32 / 10.0;
        self.c.pixels(x, y, w, 5, |a, b| {
            let dx = (a - w as f32 / 2.0) / size;
            let dy = (b - 5.0) * 1.08 / size;
            let r = dx.hypot(dy);
            let along = dx * cos + dy * sin;
            let across = (dy * cos - dx * sin).abs();
            let light = dx + dy;
            if (2.3..4.5).contains(&along) && across < 0.6 {
                Some(if on { RED } else { POINTER })
            } else if r < 3.3 {
                Some(mix(t.cap, t.cap_shade, (light / 6.4 + 0.42).clamp(0.0, 1.0)))
            } else if r < 4.6 {
                let rim = mix(t.cap_shade, t.cap, 0.12);
                Some(mix(rim, BLACK, (light / 9.0 + 0.45).clamp(0.0, 1.0)))
            } else {
                ((dx - 0.4).hypot(dy - 0.55) < 4.75).then(|| mix(t.lo, BLACK, 0.45))
            }
        });
    }

    fn dotted_knob(&mut self, x: i32, y: i32, w: i32, turn: f32, on: bool) {
        let t = self.t;
        let dark = self.c.is_dark(x, y);
        let red = Dot::Color(match (on, dark) {
            (true, _) => RED,
            (_, true) => rgb(0xe0303c),
            _ => POINTER,
        });
        let (sin, cos) = (135.0 + turn * 270.0).to_radians().sin_cos();
        let size = w as f32 / 10.0;
        let mid = w as f32 - 0.5;
        let line = 0.52 / size;
        self.c.dots(x, y, w, 5, t.ink, |a, b| {
            let dx = (a as f32 - mid) / size;
            let dy = (b as f32 - 9.5) * 1.06 / size;
            let r = dx.hypot(dy);
            let along = dx * cos + dy * sin;
            let across = (dy * cos - dx * sin).abs();
            if (2.7..6.1).contains(&along) && across < 0.7 / size {
                return red;
            }
            match t.look {
                Look::Night => {
                    let angle = (dy.atan2(dx).to_degrees() - 135.0).rem_euclid(360.0);
                    if (7.6..10.0).contains(&r) && angle <= 271.0 {
                        if angle <= turn * 270.0 + 1.0 {
                            return red;
                        }
                        return ((angle / 13.5).round() as i32 % 2 == 0 && r < 8.9).into();
                    }
                    ((r - 6.0).abs() < line).into()
                }
                Look::Line => {
                    let tick = (0..=10).any(|i| {
                        let (s, c) = (135.0 + i as f32 * 27.0).to_radians().sin_cos();
                        (mid + 9.3 * size * c).round() as i32 == a
                            && (9.5 + 9.0 * size * s).round() as i32 == b
                    });
                    (tick || (r - 7.0).abs() < line).into()
                }
                _ => {
                    if (1.5..6.6).contains(&along) && across < 2.0 {
                        return Dot::Off;
                    }
                    let light = (0.86 - (dx + dy + 2.0) / 13.0).clamp(0.1, 1.0);
                    ((r - 7.8).abs() < line || r < 7.2 && dither(a, b, light, dark)).into()
                }
            }
        });
    }

    fn switch(&mut self, i: usize) {
        let t = self.t;
        let k = &CONTROLS[i];
        let on = self.app.is_selected(i);
        let label = Ink::new(if on { WHITE } else { t.ink }).on(on.then_some(t.accent));
        self.c.put(k.x, k.y, k.name, label.bold());
        self.hit(k.x, k.y, 12, 1, Act::Select(i));

        self.c.fill(k.x, k.y + 1, 12, 1, t.slot(0.16, 0.4));
        let w = 12 / k.options.len() as i32;
        for (j, text) in k.options.iter().enumerate() {
            let x = k.x + j as i32 * w;
            let mut ink = Ink::new(t.ink);
            if self.app.song.knobs[i] == j as i32 {
                let bg = if on { t.accent } else { t.ink };
                self.c.fill(x, k.y + 1, w, 1, bg);
                ink = Ink::new(if on { WHITE } else { t.hi }).bold();
            }
            self.c.put(x + (w - text.len() as i32 + 1) / 2, k.y + 1, text, ink);
            self.hit(x, k.y + 1, w, 1, Act::Switch(i, j as i32));
        }
    }

    pub fn button(&mut self, x: i32, y: i32, w: i32, h: i32, down: bool) {
        let t = self.t;
        if t.look == Look::Blocks {
            let (right, bottom) = (w as f32 - 0.35, h as f32 * 2.0);
            self.c.pixels(x, y, w, h, |a, b| {
                let depth = b / bottom;
                Some(if a < 0.35 || a > right || b > bottom - 0.4 {
                    BLACK
                } else if down {
                    mix(if t.dark { t.led } else { t.cap_shade }, BLACK, 0.45 - 0.2 * depth)
                } else if b < 0.7 {
                    t.button_top
                } else {
                    mix(t.cap, t.cap_shade, depth * 0.85)
                })
            });
            return;
        }
        let dark = self.c.is_dark(x, y);
        let ink = match (down && t.dark, dark, t.case) {
            (true, ..) => t.led,
            (_, false, _) if t.dark => BLACK,
            (_, false, _) | (_, _, Case::Modded) => t.ink,
            _ => rgb(0xdcdcd6),
        };
        let (right, bottom) = (w * 2 - 1, h * 4 - 1);
        self.c.dots(x, y, w, h, ink, |a, b| {
            let side = a == 0 || a == right;
            let cap = b == 0 || b == bottom;
            if side || cap {
                return (side != cap).into();
            }
            match t.look {
                Look::Halftone => {
                    let edge = if a > right - 2 { 0.2 } else { 0.0 };
                    let light = 1.05 - b as f32 / (bottom + 1) as f32 * 0.75 - edge;
                    dither(a, b, if down { 0.3 } else { light.clamp(0.0, 1.0) }, dark)
                }
                Look::Night if down => true,
                _ if down => (a + b) % 2 == 0,
                _ => b == bottom - 1,
            }
            .into()
        });
    }

    /// Output while running. Stopped, the filter curve or the shape of the bass drum.
    pub fn scope(&mut self, x: i32, y: i32) {
        const W: usize = 56;
        let t = self.t;
        let knob = |i: usize| self.app.song.knobs[i] as f32 / 99.0;
        let running = self.app.playing;
        let drums = self.app.on_drums();
        let (title, curve): (_, [f32; W]) = if running {
            let wave = self.app.scope();
            // Start at a rising edge so the picture stands still
            let start = (1..900.min(wave.len())).find(|i| wave[i - 1] <= 0.0 && wave[*i] > 0.0).unwrap_or(0);
            let sample = |i: usize| wave.get(start + i * 14).copied().unwrap_or(0.0);
            ("OUTPUT", std::array::from_fn(|i| 9.5 - (sample(i) * 14.0).clamp(-9.0, 9.0)))
        } else if drums {
            let hz = 44.0 * (knob(BD_TUNE) * 1.1).exp2();
            let decay = 0.045 * (knob(BD_DECAY) * 3.6).exp2();
            let shape = |i: usize| {
                let s = i as f32 / 28.0 * 0.12;
                9.5 - 8.5 * (std::f32::consts::TAU * s * hz).sin() * (-s / decay).exp()
            };
            ("BASS DRUM", std::array::from_fn(shape))
        } else {
            let center = 4.0 + knob(CUTOFF) * 40.0;
            let damp = 1.25 - knob(RESO) * 1.08;
            let response = |i: usize| {
                let f = ((i as f32 - center) / 6.0).exp2();
                let level = -(1.0 - f * f).hypot(f * damp).log2();
                (11.0 - level * 3.2).clamp(0.0, 19.0)
            };
            ("FILTER", std::array::from_fn(response))
        };

        self.c.put(x, y, title, Ink::new(t.ink).bold());
        self.c.fill(x, y + 1, 28, 5, BLACK);
        let line = match (running, t.dark) {
            (true, _) => t.led,
            (_, true) => t.ink,
            _ => t.hi,
        };
        self.c.dots(x, y + 1, 28, 5, t.dim, |a, b| {
            let (last, now) = (curve[(a as usize).saturating_sub(1)], curve[a as usize]);
            let (top, bottom) = (last.min(now).round() as i32, last.max(now).round() as i32);
            if (top..=bottom).contains(&b) {
                return Dot::Color(line);
            }
            (!running && !drums && b as f32 > now && (a + b) % 4 == 0 && b % 2 == 0).into()
        });
    }

    /// Pattern and track row, the same on both machines
    pub fn bank(&mut self, y: i32, machine: usize) {
        let t = self.t;
        let (patterns, track) = (8 + machine * 10, 9 + machine * 10);
        let deck = self.app.decks[machine];
        self.tag(2, y, patterns);
        for i in 0..PATTERNS {
            let cursor = self.app.focus == patterns && deck.slot == i;
            let ink = if cursor {
                Ink::new(WHITE).on(t.accent)
            } else if deck.pattern == i {
                Ink::new(t.hi).on(t.ink)
            } else {
                Ink::new(if deck.queued == Some(i) { t.accent } else { t.ink })
            };
            let x = 16 + i as i32 * 3;
            self.c.put(x, y, &format!(" {} ", i + 1), ink.bold());
            self.hit(x, y, 3, 1, Act::Pattern(i));
        }

        self.tag(43, y, track);
        let active = self.app.song.in_track_mode(machine);
        for (i, p) in self.app.song.chains[machine].as_slice().iter().enumerate() {
            let cursor = self.app.focus == track && deck.link == i;
            let sounding = self.app.playing && active && deck.chain_pos == i;
            let ink = if cursor {
                Ink::new(WHITE).on(t.accent)
            } else if sounding {
                Ink::new(t.hi).on(t.ink)
            } else {
                Ink::new(if active { t.ink } else { t.dim })
            };
            let x = 54 + i as i32 * 3;
            self.c.put(x, y, &format!(" {} ", p + 1), ink.bold_if(cursor || sounding));
            self.hit(x, y, 3, 1, Act::Link(i));
        }
    }

    pub fn emphasis(&self) -> Rgb {
        if self.t.dark { self.t.led } else { self.t.accent }
    }
}
