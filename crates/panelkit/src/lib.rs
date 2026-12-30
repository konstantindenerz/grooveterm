//! Building blocks for front panels in the terminal.
//!
//! Every widget implements the ratatui [`Widget`](ratatui_core::widgets::Widget) trait and scales
//! with the area it gets. Shaded shapes use sextants, line art uses braille, see [`Look`].

mod color;
mod hits;
pub mod layout;
mod paint;
mod theme;
mod widgets;

pub use color::Rgb;
pub use hits::HitMap;
pub use paint::{Dot, Ink, Paint, remove_colours, replace_sextants};
pub use theme::{BLACK, GREY, Look, Palette, RED, Theme, WHITE, YELLOW};
pub use widgets::*;
