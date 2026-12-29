use crate::Rgb;
use serde::Deserialize;

pub const BLACK: Rgb = Rgb::hex(0x151517);
pub const WHITE: Rgb = Rgb::hex(0xf2f2ee);
pub const GREY: Rgb = Rgb::hex(0x8b8d8e);
pub const RED: Rgb = Rgb::hex(0xff2e36);
pub const YELLOW: Rgb = Rgb::hex(0xffe838);

/// How shapes are drawn, independent of the colours.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    /// Shaded with sextants
    Blocks,
    /// Thin braille outlines
    Line,
    /// Braille with dithered shading
    Halftone,
    /// Braille with glowing scales on a black panel
    Night,
}

impl Look {
    pub const ALL: [Look; 4] = [Look::Blocks, Look::Line, Look::Halftone, Look::Night];

    pub fn name(self) -> &'static str {
        ["blocks", "line", "halftone", "night"][self as usize]
    }
}

/// Colours of a case, usually read from a file. What is left out follows from the rest.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    pub name: String,
    #[serde(default)]
    pub dark: bool,
    /// Top and bottom of a panel strip
    pub panel: [Rgb; 2],
    pub ink: Rgb,
    pub dim: Rgb,
    /// Piano keys
    pub key: Rgb,
    /// Knob caps, lit and shaded
    pub cap: [Rgb; 2],
    pub accent: Rgb,
    pub led: Option<Rgb>,
    pub led_off: Option<Rgb>,
    /// Printed areas around the keys. With this set, blocks next to them are printed too
    pub print: Option<[Rgb; 2]>,
    pub button_top: Option<Rgb>,
    /// Fills the emblem behind its outline
    pub face: Option<Rgb>,
    /// Name of the emblem this case likes
    #[serde(default)]
    pub emblem: String,
}

/// Everything a widget needs to know to draw itself.
#[derive(Clone, Copy)]
pub struct Theme {
    pub look: Look,
    pub dark: bool,
    pub hi: Rgb,
    pub lo: Rgb,
    pub ink: Rgb,
    pub dim: Rgb,
    pub key: Rgb,
    pub cap: [Rgb; 2],
    pub accent: Rgb,
    pub led: Rgb,
    pub led_off: Rgb,
    /// Print around the keys and the ink on it
    pub zone: [Rgb; 2],
    /// Blocks next to the keys and the ink on them
    pub block: [Rgb; 2],
    pub button_ink: Rgb,
    pub button_top: Rgb,
    pub separator: Rgb,
    pub face: Option<Rgb>,
}

impl Theme {
    pub fn new(p: &Palette, look: Look) -> Self {
        let [hi, lo] = p.panel;
        let base = Theme {
            look,
            dark: p.dark,
            hi,
            lo,
            ink: p.ink,
            dim: p.dim,
            key: p.key,
            cap: p.cap,
            accent: p.accent,
            led: p.led.unwrap_or(RED),
            led_off: p.led_off.unwrap_or(Rgb::hex(0x5c1519)),
            zone: p.print.unwrap_or([BLACK, WHITE]),
            block: p.print.unwrap_or([hi, p.ink]),
            button_ink: if p.dark { p.ink } else { Rgb::hex(0xdcdcd6) },
            button_top: p.button_top.unwrap_or(WHITE),
            separator: p.print.map_or(GREY, |[zone, _]| zone),
            face: p.face,
        };
        if p.dark || look != Look::Night {
            return base;
        }
        // Light cases turn into a black panel printed in their colour
        let night = Rgb::hex(0x1d1d20);
        Theme {
            dark: true,
            hi: night,
            lo: Rgb::hex(0x121214),
            ink: hi,
            dim: hi.mix(BLACK, 0.3),
            key: Rgb::hex(0x2c2c31),
            accent: Rgb::hex(0xc4122a),
            block: [night, hi],
            ..base
        }
    }

    /// Recessed areas such as slots and step cells. The panel decides which depth applies.
    pub fn slot(&self, light: f32, dark: f32) -> Rgb {
        self.lo.mix(BLACK, if self.dark { dark } else { light })
    }

    /// Marks something that glows on dark panels and is printed on light ones.
    pub fn emphasis(&self) -> Rgb {
        if self.dark { self.led } else { self.accent }
    }

    /// Line on a black display
    pub fn trace(&self) -> Rgb {
        if self.dark { self.ink } else { self.hi }
    }
}
