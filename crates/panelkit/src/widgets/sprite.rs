use crate::layout::center;
use crate::{BLACK, Paint, Rgb, Theme};
use ratatui_core::{buffer::Buffer, layout::Rect, widgets::Widget};

/// Bitmap on the sextant grid, two pixels per column and three per row. `#` is ink, `o` the second colour.
/// A cell of the terminal holds two colours, so keep the two inks in cells of their own.
pub struct Sprite<'a> {
    theme: &'a Theme,
    rows: &'a [&'a str],
    filled: bool,
    ink: Rgb,
    mark: Rgb,
}

impl<'a> Sprite<'a> {
    pub fn new(theme: &'a Theme, rows: &'a [&'a str]) -> Self {
        Sprite { theme, rows, filled: false, ink: theme.ink, mark: theme.accent }
    }

    /// Paints the inside in the face colour of the theme, if it has one.
    pub fn filled(self, filled: bool) -> Self {
        Sprite { filled, ..self }
    }

    pub fn ink(self, ink: Rgb) -> Self {
        Sprite { ink, ..self }
    }

    pub fn mark(self, mark: Rgb) -> Self {
        Sprite { mark, ..self }
    }
}

impl Widget for Sprite<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let width = self.rows.iter().map(|r| r.len()).max().unwrap_or(0).div_ceil(2) as u16;
        let height = self.rows.len().div_ceil(3) as u16;
        if width == 0 || height == 0 {
            return;
        }
        // Whole steps only, anything else would smear the pixels
        let scale = (area.width / width).min(area.height / height).max(1);
        let face = self.theme.face.filter(|_| self.filled);
        let ink = if face.is_some() { BLACK } else { self.ink };
        let zoom = scale as f32;
        buf.pixels(center(area, width * scale, height * scale), |a, b| {
            let row = self.rows.get((b * 1.5 / zoom) as usize)?;
            let i = (a * 2.0 / zoom) as usize;
            match row.as_bytes().get(i) {
                Some(b'#') => return Some(ink),
                Some(b'o') => return Some(self.mark),
                _ => {}
            }
            (row.find('#')? < i && i < row.rfind('#')?).then_some(face).flatten()
        });
    }
}
