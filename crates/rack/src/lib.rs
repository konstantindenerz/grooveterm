//! Two machines on one clock, with everything needed to play and draw them.
//!
//! The host brings a screen, keys and a sound output, see [`App`] and [`Sound`].

mod app;
pub mod controls;
mod engine;
mod guide;
mod keymap;
mod session;
mod skin;
mod song;
mod ui;
mod wav;

pub use app::{App, Command, Pointer, Position, Remote, Sound};
pub use engine::{Engine, Event, Msg};
pub use guide::catalog;
pub use keymap::Key;
pub use session::{Snapshot, ignored_notice};
pub use song::{BassPattern, Gate, PATTERNS, STEPS, Song, Step, Timing};
pub use ui::draw;
pub use wav::write as write_wav;
