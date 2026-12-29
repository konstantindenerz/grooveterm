mod button;
mod knob;
mod label;
mod meter;
mod plot;
mod popup;
mod sprite;
mod switch;

pub use button::{Button, Pad};
pub use knob::Knob;
pub use label::{Edge, Led, Strip, Tag};
pub use meter::Meter;
pub use plot::Plot;
pub use popup::{Choices, Popup};
pub use sprite::Sprite;
pub use switch::Switch;

/// 4x4 Bayer matrix
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/// Sign on a control that has keys of its own
const PIN: &str = "[]";

fn dither(a: i32, b: i32, light: f32, dark: bool) -> bool {
    let limit = (BAYER[((b & 3) * 4 + (a & 3)) as usize] as f32 + 0.5) / 16.0;
    if dark { light > limit } else { light < limit }
}
