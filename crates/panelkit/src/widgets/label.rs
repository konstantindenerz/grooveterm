use crate::{BLACK, Ink, Paint, Theme, WHITE};
use ratatui_core::{buffer::Buffer, layout::Rect, widgets::Widget};

/// Number and name of a section.
pub struct Tag<'a> {
    theme: &'a Theme,
    key: char,
    name: &'a str,
    selected: bool,
}

impl<'a> Tag<'a> {
    pub fn new(theme: &'a Theme, key: char, name: &'a str) -> Self {
        Tag { theme, key, name, selected: false }
    }

    pub fn selected(self, selected: bool) -> Self {
        Tag { selected, ..self }
    }

    pub fn width(name: &str) -> u16 {
        name.len() as u16 + 5
    }
}

impl Widget for Tag<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.theme;
        let (key, name) = if self.selected {
            (Ink::new(WHITE).on(t.accent), Ink::new(t.ink))
        } else {
            (Ink::new(t.hi).on(t.ink), Ink::new(t.dim))
        };
        buf.text(area.x, area.y, &format!(" {} ", self.key), key.bold());
        buf.text(area.x + 4, area.y, self.name, name.bold());
    }
}

/// Panel surface, slightly darker towards the bottom.
pub struct Strip<'a>(pub &'a Theme);

impl Widget for Strip<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        for (j, row) in area.rows().enumerate() {
            buf.wash(row, self.0.hi.mix(self.0.lo, j as f32 / area.height as f32));
        }
    }
}

/// Fold between two strips.
pub struct Edge<'a>(pub &'a Theme);

impl Widget for Edge<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.0;
        let light = t.hi.mix(WHITE, if t.dark { 0.16 } else { 0.5 });
        let ink = Ink::new(t.lo.mix(BLACK, 0.55)).on(light);
        buf.text(area.x, area.y, &"▀".repeat(area.width as usize), ink);
    }
}

/// Filled while lit and a ring while not, so it can be read without seeing the colour.
pub struct Led<'a>(pub &'a Theme, pub bool);

impl Widget for Led<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let Led(t, on) = self;
        let paper = buf.paper(area.x, area.y);
        // A bright red would vanish on a bright case
        let color = match (on, paper.is_dark()) {
            (true, true) => t.led,
            (true, false) => t.accent,
            (false, true) => t.led_off,
            (false, false) => BLACK.mix(paper, 0.35),
        };
        buf.text(area.x, area.y, if on { "●" } else { "○" }, Ink::new(color).bold());
    }
}
