use super::dither;
use crate::{BLACK, Look, Paint, Rgb, Theme};
use ratatui_core::{buffer::Buffer, layout::Rect, widgets::Widget};

/// Push button that glows while it is held down.
pub struct Button<'a> {
    theme: &'a Theme,
    down: bool,
}

impl<'a> Button<'a> {
    pub fn new(theme: &'a Theme, down: bool) -> Self {
        Button { theme, down }
    }

    fn shaded(&self, area: Rect, buf: &mut Buffer) {
        let t = self.theme;
        let [lit, shade] = t.cap;
        let (right, bottom) = (area.width as f32 - 0.35, area.height as f32 * 2.0);
        buf.pixels(area, |a, b| {
            let depth = b / bottom;
            Some(if a < 0.35 || a > right || b > bottom - 0.4 {
                BLACK
            } else if self.down {
                (if t.dark { t.led } else { shade }).mix(BLACK, 0.45 - 0.2 * depth)
            } else if b < 0.7 {
                t.button_top
            } else {
                lit.mix(shade, depth * 0.85)
            })
        });
    }

    fn dotted(&self, area: Rect, buf: &mut Buffer) {
        let t = self.theme;
        let dark = buf.paper(area.x, area.y).is_dark();
        let ink = match (self.down && t.dark, dark) {
            (true, _) => t.led,
            (_, true) => t.button_ink,
            _ if t.dark => BLACK,
            _ => t.ink,
        };
        let (right, bottom) = (area.width as i32 * 2 - 1, area.height as i32 * 4 - 1);
        buf.dots(area, ink, |a, b| {
            let side = a == 0 || a == right;
            let cap = b == 0 || b == bottom;
            if side || cap {
                // Leaves the corners open
                return (side != cap).into();
            }
            match t.look {
                Look::Halftone if self.down => dither(a, b, 0.3, dark),
                Look::Halftone => {
                    let edge = if a > right - 2 { 0.2 } else { 0.0 };
                    let light = 1.05 - b as f32 / (bottom + 1) as f32 * 0.75 - edge;
                    dither(a, b, light.clamp(0.0, 1.0), dark)
                }
                Look::Night if self.down => true,
                _ if self.down => (a + b) % 2 == 0,
                _ => b == bottom - 1,
            }
            .into()
        });
    }
}

impl Widget for Button<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.is_empty() {
            return;
        }
        if self.theme.look == Look::Blocks { self.shaded(area, buf) } else { self.dotted(area, buf) }
    }
}

/// Step cell with a pill on it if it is set.
pub struct Pad {
    pub paper: Rgb,
    pub ink: Rgb,
    pub on: bool,
}

impl Widget for Pad {
    fn render(self, area: Rect, buf: &mut Buffer) {
        buf.wash(area, self.paper);
        let (w, h) = (area.width as i32 * 2, area.height as i32 * 4);
        let side = (w / 5).max(2);
        // One row of cells gets a flat pill, more rows a taller one with round ends
        let top = if area.height == 1 { 1 } else { h / 4 };
        buf.dots(area, self.ink, |a, b| {
            if !self.on {
                return (b == h / 2 && a == w / 2).into();
            }
            let inside = a >= side && a < w - side && b >= top && b < h - top;
            let corner = (a == side || a == w - side - 1) && (b == top || b == h - top - 1);
            (inside && (!corner || h - 2 * top < 3)).into()
        });
    }
}
