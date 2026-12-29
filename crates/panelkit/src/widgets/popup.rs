use crate::layout::{below, inset, row};
use crate::{BLACK, GREY, Ink, Paint, Theme, WHITE};
use ratatui_core::{buffer::Buffer, layout::Rect, widgets::Widget};

/// Black box on top of the panel.
pub struct Popup<'a> {
    pub theme: &'a Theme,
    pub title: &'a str,
    /// Keys, in the last line
    pub footer: &'a str,
}

impl Popup<'_> {
    pub fn inner(area: Rect) -> Rect {
        let inner = inset(below(area, 3), 3, 3);
        Rect { height: inner.height.saturating_sub(2), ..inner }
    }
}

impl Widget for Popup<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        buf.wash(area, BLACK);
        let frame = Ink::new(self.theme.trace());
        for r in [row(area, 0), row(area, area.height.saturating_sub(1))] {
            buf.text(r.x, r.y, &"─".repeat(r.width as usize), frame);
        }
        buf.text(area.x + 3, area.y + 1, self.title, frame.bold());
        buf.text(area.x + 3, area.bottom().saturating_sub(2), self.footer, Ink::new(GREY));
    }
}

/// Column of names with one picked.
pub struct Choices<'a> {
    pub theme: &'a Theme,
    pub title: &'a str,
    pub names: &'a [&'a str],
    pub at: usize,
}

impl Choices<'_> {
    /// Line of choice `i`, for the mouse.
    pub fn line(area: Rect, i: usize) -> Rect {
        row(area, i as u16 + 1)
    }
}

impl Widget for Choices<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        buf.text(area.x, area.y, self.title, Ink::new(GREY).bold());
        for (i, name) in self.names.iter().enumerate() {
            let line = Self::line(area, i);
            let picked = i == self.at;
            let ink = Ink::new(WHITE).on(picked.then_some(self.theme.accent)).bold_if(picked);
            let width = line.width.saturating_sub(2) as usize;
            if !line.is_empty() {
                buf.text(line.x, line.y, &format!(" {name:<width$}"), ink);
            }
        }
    }
}
