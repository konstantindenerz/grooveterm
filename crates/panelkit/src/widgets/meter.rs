use super::PIN;
use crate::{Ink, Paint, Theme, WHITE};
use ratatui_core::{buffer::Buffer, layout::Rect, widgets::Widget};

/// One line control for tight spaces: name, bar, value.
pub struct Meter<'a> {
    theme: &'a Theme,
    name: &'a str,
    value: &'a str,
    turn: f32,
    selected: bool,
    pinned: bool,
    faded: bool,
}

impl<'a> Meter<'a> {
    pub fn new(theme: &'a Theme, name: &'a str, value: &'a str, turn: f32) -> Self {
        Meter { theme, name, value, turn, selected: false, pinned: false, faded: false }
    }

    pub fn selected(self, selected: bool) -> Self {
        Meter { selected, ..self }
    }

    /// Shows that this one has keys of its own.
    pub fn pinned(self, pinned: bool) -> Self {
        Meter { pinned, ..self }
    }

    pub fn faded(self, faded: bool) -> Self {
        Meter { faded, ..self }
    }
}

impl Widget for Meter<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.theme;
        let name = Ink::new(if self.selected { WHITE } else { t.dim });
        buf.text(area.x, area.y, self.name, name.on(self.selected.then_some(t.accent)).bold());

        let value = self.value.len() as u16;
        let mut name_end = self.name.len() as u16 + 1;
        if self.pinned {
            buf.text(area.x + name_end, area.y, PIN, Ink::new(t.emphasis()).bold());
            name_end += PIN.len() as u16 + 1;
        }
        let start = (area.width / 2).min(10).max(name_end);
        let end = area.width.saturating_sub(if value > 0 { value.max(3) + 1 } else { 0 });
        let len = end.saturating_sub(start) as usize;
        let filled = (self.turn.clamp(0.0, 1.0) * len as f32).round() as usize;
        let ink = if self.faded { t.dim } else { t.ink };
        buf.text(area.x + start, area.y, &"━".repeat(filled), Ink::new(ink));
        buf.text(area.x + start + filled as u16, area.y, &"─".repeat(len - filled), Ink::new(t.dim));
        buf.text(area.right().saturating_sub(value), area.y, self.value, Ink::new(t.ink).bold());
    }
}
