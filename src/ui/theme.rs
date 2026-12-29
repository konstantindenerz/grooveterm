use super::canvas::{Rgb, mix, rgb};

pub const BLACK: Rgb = rgb(0x151517);
pub const WHITE: Rgb = rgb(0xf2f2ee);
pub const GREY: Rgb = rgb(0x8b8d8e);
pub const RED: Rgb = rgb(0xff2e36);
pub const ORANGE: Rgb = rgb(0xff6a3c);
pub const POINTER: Rgb = rgb(0xc4122a);
pub const YELLOW: Rgb = rgb(0xffe838);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Case {
    Silver,
    Yellow,
    C64,
    Modded,
}

impl Case {
    pub const ALL: [Case; 4] = [Case::Silver, Case::Yellow, Case::C64, Case::Modded];

    pub fn name(self) -> &'static str {
        ["silver", "yellow", "c64", "modded"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    Blocks,
    Line,
    Halftone,
    Night,
}

impl Look {
    pub const ALL: [Look; 4] = [Look::Blocks, Look::Line, Look::Halftone, Look::Night];

    pub fn name(self) -> &'static str {
        ["blocks", "line", "halftone", "night"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Badge {
    Digits,
    Smiley,
}

impl Badge {
    pub fn name(self) -> &'static str {
        ["303", "smiley"][self as usize]
    }
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub case: Case,
    pub look: Look,
    pub dark: bool,
    /// Panel colour at the top and at the bottom of a strip
    pub hi: Rgb,
    pub lo: Rgb,
    pub ink: Rgb,
    pub dim: Rgb,
    pub key: Rgb,
    pub cap: Rgb,
    pub cap_shade: Rgb,
    pub accent: Rgb,
    pub led: Rgb,
    pub led_off: Rgb,
    /// Printed areas around the keys
    pub zone: Rgb,
    pub zone_ink: Rgb,
    pub number: Rgb,
    pub button_top: Rgb,
    pub separator: Rgb,
}

impl Theme {
    pub fn new(case: Case, look: Look) -> Self {
        let [hi, lo, ink, dim, key, cap, cap_shade, accent] = match case {
            Case::Silver => [0xd6d7d2, 0xb9bab5, 0x191a1c, 0x55585a, 0xe9eae5, 0xf4f4f0, 0x8d8f8c, 0xc01028],
            Case::Yellow => [0xf0c52e, 0xd9a514, 0x1c1709, 0x5a4509, 0xf7f0d8, 0xfff8dc, 0x9a8648, 0xb80f22],
            Case::C64 => [0x8378cf, 0x6458b4, 0x130c3a, 0x2a1f66, 0xc9c3f5, 0xdad5ff, 0x5b4fa6, 0x7a0f2c],
            Case::Modded => [0x282a2c, 0x1b1c1e, 0x86a3bf, 0x6c87a1, 0x1d1f21, 0x74797d, 0x303336, 0xc4122a],
        }
        .map(rgb);
        let base = Theme {
            case,
            look,
            dark: false,
            hi,
            lo,
            ink,
            dim,
            key,
            cap,
            cap_shade,
            accent,
            led: RED,
            led_off: rgb(0x5c1519),
            zone: BLACK,
            zone_ink: WHITE,
            number: BLACK,
            button_top: WHITE,
            separator: GREY,
        };
        let steel = rgb(0x6f8ba7);
        match (case, look) {
            // Steel blue print and orange LEDs
            (Case::Modded, _) => Theme {
                dark: true,
                led: rgb(0xff5230),
                led_off: rgb(0x4a4d50),
                zone: steel,
                zone_ink: rgb(0x121315),
                number: WHITE,
                button_top: rgb(0x8f9498),
                separator: steel,
                ..base
            },
            // Black panel, printed in the colour of the case
            (_, Look::Night) => Theme {
                dark: true,
                hi: rgb(0x1d1d20),
                lo: rgb(0x121214),
                ink: hi,
                dim: mix(hi, BLACK, 0.3),
                key: rgb(0x2c2c31),
                accent: rgb(0xc4122a),
                ..base
            },
            _ => base,
        }
    }

    /// Recessed areas: switch slots and step cells
    pub fn slot(&self, light: f32, dark: f32) -> Rgb {
        mix(self.lo, BLACK, if self.dark { dark } else { light })
    }
}
