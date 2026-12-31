use crate::Rgb;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::{Color, Modifier};
use std::sync::LazyLock;

/// Colours of a text. Without `bg` the panel behind it stays.
#[derive(Clone, Copy)]
pub struct Ink {
    fg: Rgb,
    bg: Option<Rgb>,
    bold: bool,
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

/// Drawing on a ratatui buffer. Everything outside of the buffer is ignored.
pub trait Paint {
    fn text(&mut self, x: u16, y: u16, text: &str, ink: Ink);
    fn centered(&mut self, area: Rect, text: &str, ink: Ink);
    fn wash(&mut self, area: Rect, bg: Rgb);
    fn paper(&self, x: u16, y: u16) -> Rgb;

    /// Shades an area with sextants. `shade` gets the position in columns and half rows and
    /// returns `None` where the panel shows through.
    fn pixels(&mut self, area: Rect, shade: impl Fn(f32, f32) -> Option<Rgb>);

    /// Draws with braille, two by four dots per cell.
    fn dots(&mut self, area: Rect, ink: Rgb, dot: impl Fn(i32, i32) -> Dot);
}

impl Paint for Buffer {
    fn text(&mut self, x: u16, y: u16, text: &str, ink: Ink) {
        for (x, ch) in (x..).zip(text.chars()) {
            let Some(cell) = self.cell_mut((x, y)) else { return };
            cell.set_char(ch).set_fg(ink.fg.into());
            if let Some(bg) = ink.bg {
                cell.set_bg(bg.into());
            }
            cell.modifier = if ink.bold { Modifier::BOLD } else { Modifier::empty() };
        }
    }

    fn centered(&mut self, area: Rect, text: &str, ink: Ink) {
        let len = text.chars().count() as i32;
        let x = area.x as i32 + (area.width as i32 - len).div_euclid(2);
        self.text(x.max(0) as u16, area.y, text, ink);
    }

    fn wash(&mut self, area: Rect, bg: Rgb) {
        for at in area.intersection(self.area).positions() {
            let cell = &mut self[at];
            cell.reset();
            cell.set_bg(bg.into());
        }
    }

    fn paper(&self, x: u16, y: u16) -> Rgb {
        self.cell((x, y)).map_or(crate::BLACK, |c| c.bg.into())
    }

    fn pixels(&mut self, area: Rect, shade: impl Fn(f32, f32) -> Option<Rgb>) {
        for at in area.intersection(self.area).positions() {
            let (i, j) = ((at.x - area.x) as f32, (at.y - area.y) as f32);
            let paper = self.paper(at.x, at.y);
            let px: [Rgb; 6] = std::array::from_fn(|k| {
                let mut sum = [0.0; 3];
                for s in 0..9 {
                    let sub_x = ((k % 2) as f32 + ((s / 3) as f32 + 0.5) / 3.0) / 2.0;
                    let sub_y = ((k / 2) as f32 + ((s % 3) as f32 + 0.5) / 3.0) / 3.0;
                    let c = shade(i + sub_x, (j + sub_y) * 2.0).unwrap_or(paper);
                    for (total, v) in sum.iter_mut().zip(c.0) {
                        *total += v / 9.0;
                    }
                }
                Rgb(sum)
            });
            let (mask, fg, bg) = best_split(&px);
            let cell = &mut self[at];
            cell.set_char(SEXTANTS[mask]).set_fg(fg.into()).set_bg(bg.into());
            cell.modifier = Modifier::empty();
        }
    }

    fn dots(&mut self, area: Rect, ink: Rgb, dot: impl Fn(i32, i32) -> Dot) {
        for at in area.intersection(self.area).positions() {
            let (i, j) = ((at.x - area.x) as i32, (at.y - area.y) as i32);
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
                let cell = &mut self[at];
                cell.set_char(char::from_u32(0x2800 + bits).unwrap()).set_fg(color.into());
                cell.modifier = Modifier::empty();
            }
        }
    }
}

/// Splits six pixels into the two groups whose average colours fit best.
fn best_split(px: &[Rgb; 6]) -> (usize, Rgb, Rgb) {
    let sum = |mask: usize| {
        let mut total = [0.0; 3];
        for (_, p) in px.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1) {
            for (t, v) in total.iter_mut().zip(p.0) {
                *t += v;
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
    (mask, Rgb(sum(mask).map(|v| v / n)), Rgb(sum(63 - mask).map(|v| v / (6.0 - n))))
}

/// Turns sextants into half blocks, for terminals without the Unicode 13 glyphs.
pub fn replace_sextants(buf: &mut Buffer) {
    for cell in &mut buf.content {
        let Some(ch) = cell.symbol().chars().next().filter(|c| ('\u{1fb00}'..='\u{1fb3b}').contains(c))
        else {
            continue;
        };
        let mask = SEXTANTS.iter().position(|s| *s == ch).unwrap_or(0);
        // The middle row counts for both halves
        let share = |bits: [usize; 4]| bits.iter().filter(|b| mask >> **b & 1 == 1).count() as f32 / 4.0;
        let (fg, bg) = (Rgb::from(cell.fg), Rgb::from(cell.bg));
        let top = bg.mix(fg, share([0, 1, 2, 3]));
        let bottom = bg.mix(fg, share([2, 3, 4, 5]));
        cell.set_char('▀').set_fg(top.into()).set_bg(bottom.into());
    }
}

/// Takes all colours out and inverts the cells that one of `papers` fills, so the cursor and the
/// switches stay visible. With `NO_COLOR` crossterm would lose the inversion at the next colour.
///
/// The first paper is the one of the cursor. The others mark what is on or loaded, they are also
/// faint and underlined, so that a mark next to the cursor is not taken for it.
pub fn remove_colours(buf: &mut Buffer, papers: &[Rgb]) {
    for cell in &mut buf.content {
        match papers.iter().position(|paper| cell.bg == (*paper).into()) {
            Some(0) => cell.modifier |= Modifier::REVERSED,
            Some(_) => cell.modifier = Modifier::REVERSED | Modifier::UNDERLINED | Modifier::DIM,
            None => {}
        }
        cell.set_fg(Color::Reset).set_bg(Color::Reset);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_finds_a_clean_edge() {
        let (black, white) = (Rgb::hex(0), Rgb::hex(0xffffff));
        let (mask, fg, bg) = best_split(&[white, black, white, black, white, black]);
        assert_eq!((SEXTANTS[mask], fg, bg), ('▌', white, black));
    }

    #[test]
    fn the_cursor_can_be_seen_without_colours() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 3, 1));
        buf.text(0, 0, "a", Ink::new(crate::WHITE).on(crate::RED));
        buf.text(1, 0, "b", Ink::new(crate::WHITE).on(crate::BLACK));
        buf.text(2, 0, "c", Ink::new(crate::BLACK).on(crate::YELLOW).bold());
        remove_colours(&mut buf, &[crate::RED, crate::YELLOW]);
        assert_eq!([0, 1, 2].map(|x| buf[(x, 0)].modifier.contains(Modifier::REVERSED)), [true, false, true]);
        assert!(buf.content.iter().all(|c| c.fg == Color::Reset && c.bg == Color::Reset));
        // Something that is only marked does not look like the cursor
        assert_eq!(buf[(0, 0)].modifier, Modifier::REVERSED);
        assert_eq!(buf[(2, 0)].modifier, Modifier::REVERSED | Modifier::UNDERLINED | Modifier::DIM);
    }

    #[test]
    fn sextants_match_unicode() {
        assert_eq!(SEXTANTS[1], '\u{1fb00}');
        assert_eq!(SEXTANTS[22], '\u{1fb14}');
        assert_eq!(SEXTANTS[62], '\u{1fb3b}');
    }

    #[test]
    fn drawing_outside_of_the_buffer_is_ignored() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 4, 2));
        let far = Rect::new(2, 1, 9, 9);
        buf.text(3, 1, "long text", Ink::new(crate::WHITE));
        buf.wash(far, crate::RED);
        buf.pixels(far, |_, _| Some(crate::WHITE));
        buf.dots(far, crate::WHITE, |_, _| Dot::On);
        assert_eq!(buf.paper(0, 0), Rgb::hex(0));
    }
}
