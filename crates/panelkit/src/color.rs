use ratatui_core::style::Color;
use serde::{Deserialize, Deserializer, de::Error};

/// Colour with room for mixing. Rounded only when it reaches the terminal.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgb(pub [f32; 3]);

impl Rgb {
    pub const fn hex(v: u32) -> Self {
        Rgb([(v >> 16 & 255) as f32, (v >> 8 & 255) as f32, (v & 255) as f32])
    }

    pub fn mix(self, other: Rgb, t: f32) -> Self {
        Rgb(std::array::from_fn(|i| self.0[i] + (other.0[i] - self.0[i]) * t))
    }

    pub fn is_dark(self) -> bool {
        let [r, g, b] = self.0;
        r * 0.3 + g * 0.59 + b * 0.11 < 95.0
    }
}

impl From<Rgb> for Color {
    fn from(c: Rgb) -> Self {
        let [r, g, b] = c.0.map(|v| v.round() as u8);
        Color::Rgb(r, g, b)
    }
}

impl From<Color> for Rgb {
    /// Anything but true colour counts as black.
    fn from(c: Color) -> Self {
        match c {
            Color::Rgb(r, g, b) => Rgb([r, g, b].map(f32::from)),
            _ => Rgb([0.0; 3]),
        }
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        let digits = text.strip_prefix('#').filter(|t| t.len() == 6);
        digits
            .and_then(|t| u32::from_str_radix(t, 16).ok())
            .map(Rgb::hex)
            .ok_or_else(|| D::Error::custom(format!("{text:?} is not a colour like #ff8800")))
    }
}
