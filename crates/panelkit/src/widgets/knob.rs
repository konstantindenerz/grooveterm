use super::{PIN, dither};
use crate::layout::{center, row};
use crate::{BLACK, Dot, Ink, Look, Paint, RED, Rgb, Theme, WHITE};
use ratatui_core::{buffer::Buffer, layout::Rect, widgets::Widget};

const POINTER: Rgb = Rgb::hex(0xc4122a);

/// Rotary knob with its name on top and the value in the middle.
pub struct Knob<'a> {
    theme: &'a Theme,
    name: &'a str,
    value: &'a str,
    turn: f32,
    selected: bool,
    pinned: bool,
}

/// Position on the knob. The cap has a radius of about 5.
struct Polar {
    r: f32,
    /// Along the pointer
    along: f32,
    across: f32,
}

impl<'a> Knob<'a> {
    /// `turn` runs from 0 to 1.
    pub fn new(theme: &'a Theme, name: &'a str, value: &'a str, turn: f32) -> Self {
        Knob { theme, name, value, turn, selected: false, pinned: false }
    }

    pub fn selected(self, selected: bool) -> Self {
        Knob { selected, ..self }
    }

    /// Shows that this one has keys of its own.
    pub fn pinned(self, pinned: bool) -> Self {
        Knob { pinned, ..self }
    }

    fn polar(&self, dx: f32, dy: f32) -> Polar {
        let (sin, cos) = (135.0 + self.turn * 270.0).to_radians().sin_cos();
        Polar { r: dx.hypot(dy), along: dx * cos + dy * sin, across: (dy * cos - dx * sin).abs() }
    }

    fn shaded(&self, area: Rect, size: f32, buf: &mut Buffer) {
        let [lit, shade] = self.theme.cap;
        let (mid_x, mid_y) = (area.width as f32 / 2.0, area.height as f32);
        let pointer = if self.selected { RED } else { POINTER };
        buf.pixels(area, |a, b| {
            let (dx, dy) = ((a - mid_x) / size, (b - mid_y) * 1.08 / size);
            let p = self.polar(dx, dy);
            let light = dx + dy;
            if (2.3..4.5).contains(&p.along) && p.across < 0.6 {
                Some(pointer)
            } else if p.r < 3.3 {
                Some(lit.mix(shade, (light / 6.4 + 0.42).clamp(0.0, 1.0)))
            } else if p.r < 4.6 {
                Some(shade.mix(lit, 0.12).mix(BLACK, (light / 9.0 + 0.45).clamp(0.0, 1.0)))
            } else {
                // Shadow on the panel
                ((dx - 0.4).hypot(dy - 0.55) < 4.75).then(|| self.theme.lo.mix(BLACK, 0.45))
            }
        });
    }

    fn dotted(&self, area: Rect, size: f32, buf: &mut Buffer) {
        let dark = buf.paper(area.x, area.y).is_dark();
        let red = Dot::Color(match (self.selected, dark) {
            (true, _) => RED,
            (_, true) => Rgb::hex(0xe0303c),
            _ => POINTER,
        });
        let (mid_x, mid_y) = (area.width as f32 - 0.5, area.height as f32 * 2.0 - 0.5);
        let line = 0.52 / size;
        buf.dots(area, self.theme.ink, |a, b| {
            let (dx, dy) = ((a as f32 - mid_x) / size, (b as f32 - mid_y) * 1.06 / size);
            let p = self.polar(dx, dy);
            if (2.7..6.1).contains(&p.along) && p.across < 0.7 / size {
                return red;
            }
            match self.theme.look {
                Look::Night => {
                    let angle = (dy.atan2(dx).to_degrees() - 135.0).rem_euclid(360.0);
                    if (7.6..10.0).contains(&p.r) && angle <= 271.0 {
                        if angle <= self.turn * 270.0 + 1.0 {
                            return red;
                        }
                        return ((angle / 13.5).round() as i32 % 2 == 0 && p.r < 8.9).into();
                    }
                    ((p.r - 6.0).abs() < line).into()
                }
                Look::Line => {
                    let tick = (0..=10).any(|i| {
                        let (sin, cos) = (135.0 + i as f32 * 27.0).to_radians().sin_cos();
                        let (x, y) = (mid_x + 9.3 * size * cos, mid_y + 9.0 * size * sin);
                        (x.round(), y.round()) == (a as f32, b as f32)
                    });
                    (tick || (p.r - 7.0).abs() < line).into()
                }
                _ => {
                    if (1.5..6.6).contains(&p.along) && p.across < 2.0 {
                        return Dot::Off;
                    }
                    let light = (0.86 - (dx + dy + 2.0) / 13.0).clamp(0.1, 1.0);
                    ((p.r - 7.8).abs() < line || p.r < 7.2 && dither(a, b, light, dark)).into()
                }
            }
        });
    }
}

impl Widget for Knob<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.height < 4 || area.width < 6 {
            return;
        }
        let t = self.theme;
        // Keeps a column to the next knob. Even width and odd height leave a middle for the value
        let width = (area.width - 1) & !1;
        let height = (area.height - 1).min(width / 2 + 1);
        let height = if height % 2 == 0 { height - 1 } else { height };
        let whole = center(area, width, height + 1);
        let cap = Rect { y: whole.y + 1, height, ..whole };
        let size = (width as f32 / 10.0).min(height as f32 / 5.0);

        if t.look == Look::Blocks {
            self.shaded(cap, size, buf)
        } else {
            self.dotted(cap, size, buf)
        }

        let name = Ink::new(if self.selected { WHITE } else { t.ink });
        buf.centered(row(whole, 0), self.name, name.on(self.selected.then_some(t.accent)).bold());

        let ink = if t.look == Look::Blocks {
            let [lit, shade] = t.cap;
            let paper = lit.mix(shade, 0.4);
            Ink::new(if paper.is_dark() { WHITE } else { BLACK }).on(paper)
        } else {
            Ink::new(if t.dark { WHITE } else { t.ink })
        };
        let x = cap.x + width / 2 - (self.value.len() as u16).div_ceil(2);
        buf.text(x, cap.y + height / 2, self.value, ink.bold());
        if self.pinned {
            buf.text(cap.x + width / 2 - 1, cap.y + height / 2 + 1, PIN, ink.bold());
        }
    }
}
