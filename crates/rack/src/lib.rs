//! Two machines on one clock, with everything needed to play and draw them.
//!
//! The host brings a screen, keys and a sound output, see [`App`] and [`Sound`].

mod app;
pub mod controls;
mod engine;
mod keymap;
mod session;
mod skin;
mod song;
mod ui;
mod wav;

pub use app::{App, Pointer, Position, Sound};
pub use engine::{Engine, Msg};
pub use keymap::Key;
pub use song::Song;
pub use ui::draw;
pub use wav::write as write_wav;
