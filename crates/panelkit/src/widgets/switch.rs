use super::PIN;
use crate::layout::row;
use crate::{Ink, Paint, Theme, WHITE};
use ratatui_core::{buffer::Buffer, layout::Rect, widgets::Widget};

/// Slide switch: name on top, all positions below.
pub struct Switch<'a> {
    theme: &'a Theme,
    name: &'a str,
    positions: &'a [&'a str],
    at: usize,
    selected: bool,
    pinned: bool,
}

impl<'a> Switch<'a> {
    pub fn new(theme: &'a Theme, name: &'a str, positions: &'a [&'a str], at: usize) -> Self {
        Switch { theme, name, positions, at, selected: false, pinned: false }
    }

    pub fn selected(self, selected: bool) -> Self {
        Switch { selected, ..self }
    }

    /// Shows that this one has keys of its own.
    pub fn pinned(self, pinned: bool) -> Self {
        Switch { pinned, ..self }
    }

    /// Where position `i` of `count` is drawn, for the mouse.
    pub fn position_area(area: Rect, i: usize, count: usize) -> Rect {
        let width = area.width / count.max(1) as u16;
        Rect { x: area.x + i as u16 * width, width, ..row(area, 1) }
    }
}

impl Widget for Switch<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.theme;
        let name = Ink::new(if self.selected { WHITE } else { t.ink });
        buf.text(area.x, area.y, self.name, name.on(self.selected.then_some(t.accent)).bold());
        if self.pinned {
            let x = area.right().saturating_sub(PIN.len() as u16);
            buf.text(x, area.y, PIN, Ink::new(t.emphasis()).bold());
        }
        buf.wash(row(area, 1), t.slot(0.16, 0.4));
        for (i, text) in self.positions.iter().enumerate() {
            let slot = Self::position_area(area, i, self.positions.len());
            let mut ink = Ink::new(t.ink);
            if i == self.at {
                buf.wash(slot, if self.selected { t.accent } else { t.ink });
                ink = Ink::new(if self.selected { WHITE } else { t.hi }).bold();
            }
            let x = slot.x + (slot.width.saturating_sub(text.len() as u16)).div_ceil(2);
            buf.text(x, slot.y, text, ink);
        }
    }
}
