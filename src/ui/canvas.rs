//! Grid of cells with pixel drawing: sextants for shaded shapes, braille for line art.

use std::collections::HashMap;
use std::sync::LazyLock;

pub type Rgb = [f32; 3];

pub const fn rgb(hex: u32) -> Rgb {
    [(hex >> 16 & 255) as f32, (hex >> 8 & 255) as f32, (hex & 255) as f32]
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

#[derive(Clone, Copy)]
pub struct Cell {
    pub ch: char,
    pub fg: Rgb,
    pub bg: Rgb,
    pub bold: bool,
}

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub cells: Vec<Cell>,
    /// Added to every position, so a panel can be drawn anywhere
    pub ox: i32,
    pub oy: i32,
}

/// Colours of a text. `bg: None` keeps what is there.
#[derive(Clone, Copy)]
pub struct Ink {
    pub fg: Rgb,
    pub bg: Option<Rgb>,
    pub bold: bool,
}

impl Ink {
    pub fn new(fg: Rgb) -> Self {
        Ink { fg, bg: None, bold: false }
    }

    pub fn on(self, bg: impl Into<Option<Rgb>>) -> Self {
        Ink { bg: bg.into(), ..self }
    }

    pub fn bold(self) -> Self {
        self.bold_if(true)
    }

    pub fn bold_if(self, bold: bool) -> Self {
        Ink { bold, ..self }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Dot {
    Off,
    On,
    /// Wins over plain dots in the same cell, which can only have one colour
    Color(Rgb),
}

impl From<bool> for Dot {
    fn from(on: bool) -> Self {
        if on { Dot::On } else { Dot::Off }
    }
}

const BRAILLE: [[u32; 2]; 4] = [[1, 8], [2, 16], [4, 32], [64, 128]];

/// Bit order: left to right, top to bottom. Unicode leaves out the masks that are half blocks.
static SEXTANTS: LazyLock<[char; 64]> = LazyLock::new(|| {
    std::array::from_fn(|m| match m as u32 {
        0 => ' ',
        21 => '▌',
        42 => '▐',
        63 => '█',
        m => char::from_u32(0x1fb00 + m - 1 - (m > 21) as u32 - (m > 42) as u32).unwrap(),
    })
});

/// Which pixels of a cell each sextant fills, for tests and for the half block fallback.
static MASKS: LazyLock<HashMap<char, usize>> =
    LazyLock::new(|| SEXTANTS.iter().enumerate().map(|(m, c)| (*c, m)).collect());

impl Canvas {
    pub fn new(w: i32, h: i32, bg: Rgb) -> Self {
        let cell = Cell { ch: ' ', fg: bg, bg, bold: false };
        Canvas { w, h, cells: vec![cell; (w * h) as usize], ox: 0, oy: 0 }
    }

    fn at(&mut self, x: i32, y: i32) -> Option<&mut Cell> {
        let (x, y) = (x + self.ox, y + self.oy);
        let inside = (0..self.w).contains(&x) && (0..self.h).contains(&y);
        inside.then(|| &mut self.cells[(y * self.w + x) as usize])
    }

    pub fn put(&mut self, x: i32, y: i32, text: &str, ink: Ink) {
        for (i, ch) in text.chars().enumerate() {
            if let Some(cell) = self.at(x + i as i32, y) {
                *cell = Cell { ch, fg: ink.fg, bg: ink.bg.unwrap_or(cell.bg), bold: ink.bold };
            }
        }
    }

    pub fn center(&mut self, x: i32, w: i32, y: i32, text: &str, ink: Ink) {
        let len = text.chars().count() as i32;
        self.put(x + (w - len).div_euclid(2), y, text, ink);
    }

    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, bg: Rgb) {
        for j in 0..h {
            for i in 0..w {
                if let Some(cell) = self.at(x + i, y + j) {
                    *cell = Cell { ch: ' ', fg: cell.fg, bg, bold: false };
                }
            }
        }
    }

    pub fn is_dark(&mut self, x: i32, y: i32) -> bool {
        self.at(x, y).is_none_or(|c| c.bg[0] * 0.3 + c.bg[1] * 0.59 + c.bg[2] * 0.11 < 95.0)
    }

    /// Shades an area with sextants. `shade` gets the position in columns and half rows and
    /// returns `None` where the panel shows through.
    pub fn pixels(&mut self, x: i32, y: i32, w: i32, h: i32, shade: impl Fn(f32, f32) -> Option<Rgb>) {
        for j in 0..h {
            for i in 0..w {
                let Some(cell) = self.at(x + i, y + j) else { continue };
                let px: [Rgb; 6] = std::array::from_fn(|k| {
                    let mut sum = [0.0; 3];
                    for s in 0..9 {
                        let sub_x = ((k % 2) as f32 + ((s / 3) as f32 + 0.5) / 3.0) / 2.0;
                        let sub_y = ((k / 2) as f32 + ((s % 3) as f32 + 0.5) / 3.0) / 3.0;
                        let c = shade(i as f32 + sub_x, (j as f32 + sub_y) * 2.0).unwrap_or(cell.bg);
                        for q in 0..3 {
                            sum[q] += c[q] / 9.0;
                        }
                    }
                    sum
                });
                let (mask, fg, bg) = split(&px);
                *cell = Cell { ch: SEXTANTS[mask], fg, bg, bold: false };
            }
        }
    }

    /// Draws with braille, two by four dots per cell.
    pub fn dots(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Rgb, dot: impl Fn(i32, i32) -> Dot) {
        for j in 0..h {
            for i in 0..w {
                let mut bits = 0;
                let mut color = ink;
                for (b, row) in BRAILLE.iter().enumerate() {
                    for (a, bit) in row.iter().enumerate() {
                        match dot(i * 2 + a as i32, j * 4 + b as i32) {
                            Dot::Off => continue,
                            Dot::On => {}
                            Dot::Color(c) => color = c,
                        }
                        bits |= bit;
                    }
                }
                if bits > 0 {
                    let ch = char::from_u32(0x2800 + bits).unwrap();
                    self.put(x + i, y + j, ch.encode_utf8(&mut [0; 4]), Ink::new(color));
                }
            }
        }
    }

    /// Upper half blocks instead of sextants, for terminals without the Unicode 13 glyphs.
    pub fn without_sextants(&mut self) {
        for cell in &mut self.cells {
            if !('\u{1fb00}'..='\u{1fb3b}').contains(&cell.ch) {
                continue;
            }
            let mask = MASKS[&cell.ch];
            // The middle row counts for both halves
            let share = |bits: [usize; 4]| bits.iter().filter(|b| mask >> **b & 1 == 1).count() as f32 / 4.0;
            let (top, bottom) = (share([0, 1, 2, 3]), share([2, 3, 4, 5]));
            let (fg, bg) = (cell.fg, cell.bg);
            *cell = Cell { ch: '▀', fg: mix(bg, fg, top), bg: mix(bg, fg, bottom), bold: false };
        }
    }
}

/// Splits six pixels into the two groups whose average colours fit best.
fn split(px: &[Rgb; 6]) -> (usize, Rgb, Rgb) {
    let sum = |mask: usize| {
        let mut total = [0.0; 3];
        for (_, p) in px.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1) {
            for q in 0..3 {
                total[q] += p[q];
            }
        }
        total
    };
    let mut best = (f32::MIN, 1);
    // The upper half of the masks are the same splits with the colours swapped
    for mask in 1..32usize {
        let n = mask.count_ones() as f32;
        let (a, b) = (sum(mask), sum(63 - mask));
        let fit: f32 = (0..3).map(|q| a[q] * a[q] / n + b[q] * b[q] / (6.0 - n)).sum();
        if fit > best.0 {
            best = (fit, mask);
        }
    }
    let mask = best.1;
    let n = mask.count_ones() as f32;
    (mask, sum(mask).map(|v| v / n), sum(63 - mask).map(|v| v / (6.0 - n)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_finds_a_clean_edge() {
        let (black, white) = ([0.0; 3], [255.0; 3]);
        let (mask, fg, bg) = split(&[white, black, white, black, white, black]);
        assert_eq!((SEXTANTS[mask], fg, bg), ('▌', white, black));
    }

    #[test]
    fn sextants_match_unicode() {
        assert_eq!(SEXTANTS[1], '\u{1fb00}');
        assert_eq!(SEXTANTS[22], '\u{1fb14}');
        assert_eq!(SEXTANTS[62], '\u{1fb3b}');
    }
}
