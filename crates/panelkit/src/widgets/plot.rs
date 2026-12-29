use crate::layout::below;
use crate::{BLACK, Dot, Ink, Paint, Rgb, Theme};
use ratatui_core::{buffer::Buffer, layout::Rect, widgets::Widget};

/// Black display with a curve. The curve maps 0..1 to -1..1.
pub struct Plot<'a> {
    theme: &'a Theme,
    title: &'a str,
    curve: &'a dyn Fn(f32) -> f32,
    line: Rgb,
    filled: bool,
}

impl<'a> Plot<'a> {
    pub fn new(theme: &'a Theme, title: &'a str, curve: &'a dyn Fn(f32) -> f32) -> Self {
        Plot { theme, title, curve, line: theme.trace(), filled: false }
    }

    pub fn line(self, line: Rgb) -> Self {
        Plot { line, ..self }
    }

    /// Dots the area below the curve.
    pub fn filled(self) -> Self {
        Plot { filled: true, ..self }
    }
}

impl Widget for Plot<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        buf.text(area.x, area.y, self.title, Ink::new(self.theme.ink).bold());
        let screen = below(area, 1).intersection(buf.area);
        buf.wash(screen, BLACK);
        if screen.is_empty() {
            return;
        }
        let bottom = screen.height as f32 * 4.0 - 1.0;
        let width = screen.width as usize * 2;
        let heights: Vec<f32> = (0..width)
            .map(|i| (0.5 - (self.curve)(i as f32 / width as f32).clamp(-1.0, 1.0) / 2.0) * bottom)
            .collect();
        buf.dots(screen, self.theme.dim, |a, b| {
            let (last, now) = (heights[(a as usize).saturating_sub(1)], heights[a as usize]);
            if (last.min(now).round() as i32..=last.max(now).round() as i32).contains(&b) {
                return Dot::Color(self.line);
            }
            (self.filled && b as f32 > now && (a + b) % 4 == 0 && b % 2 == 0).into()
        });
    }
}
