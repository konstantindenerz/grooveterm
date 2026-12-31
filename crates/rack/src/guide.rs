//! What the guide on the web page needs to explain the panels: names, keys and where things are.
//! Lines of fields with tabs between them, so the page needs no copy of the tables in here.

use crate::app::{App, Command};
use crate::controls::{CONTROLS, Machine, Section, controls_of};
use crate::keymap::{Context, EVERYWHERE, LIVE, bindings};
use std::fmt::Write;

const CONTEXTS: [Context; 11] = [
    Context::Knobs,
    Context::Switches,
    Context::BassSteps,
    Context::DrumSteps,
    Context::Patterns,
    Context::Track,
    Context::Piano,
    Context::Pads,
    Context::Mute,
    Context::Jump,
    Context::Themes,
];

/// All controls and all keys.
///
/// - `control`, number, machine, section, name, text, values
/// - `key`, where it works, label, text
pub fn catalog() -> String {
    let mut out = String::new();
    for machine in Machine::ALL {
        for section in Section::ALL {
            for i in controls_of(machine, section) {
                let k = &CONTROLS[*i];
                let values =
                    if k.is_switch() { k.options.join(" ") } else { format!("{} to {}", k.min, k.max) };
                let [m, digit, title] = [machine.name(), &section.digit().to_string(), section.name(machine)];
                _ = writeln!(out, "control\t{i}\t{m}\t{digit} {title}\t{}\t{}\t{values}", k.name, k.info);
            }
        }
    }
    let tables = [("Everywhere".to_string(), EVERYWHERE), ("Live".to_string(), LIVE)];
    let contexts = CONTEXTS.map(|c| (format!("{c:?}"), bindings(c)));
    for (place, table) in tables.into_iter().chain(contexts) {
        // Also the keys that have no place in the key bar
        for (keys, does) in table.iter().filter_map(|b| b.listed()) {
            _ = writeln!(out, "key\t{place}\t{keys}\t{does}");
        }
    }
    out
}

impl App {
    /// Everything on the panel that reacts to the mouse, as last drawn. The later one is on top.
    ///
    /// Kind, number, x, y, width, height
    pub fn spots(&self) -> String {
        let mut out = String::new();
        for (r, command) in self.hits.iter() {
            let (kind, n) = match *command {
                Command::Grab(i) | Command::Select(i) | Command::Set(i, _) => ("control", i),
                Command::Section(i) => ("section", i),
                Command::RunStop => ("run", 0),
                Command::StartWriting => ("write", 0),
                Command::PickStep(i) => ("step", i),
                Command::AccentAt(i) => ("accent", i),
                Command::SlideAt(i) => ("slide", i),
                Command::HitAt(voice, _) | Command::PickVoice(voice) => ("voice", voice),
                Command::Mute(voice) => ("mute", voice),
                Command::PlayNote(note) => ("note", note as usize),
                Command::SetGate(_) => ("gate", 0),
                Command::SetOctave(_) => ("octave", 0),
                Command::ToggleTriplets | Command::ChangeLength(_) => ("timing", 0),
                Command::LoadSlot(i) => ("pattern", i),
                Command::PickLink(i) => ("track", i),
                Command::Swap => ("other", 0),
                Command::QueueOther(_) => ("queue", 0),
                Command::Close | Command::Stay => ("popup", 0),
                _ => continue,
            };
            _ = writeln!(out, "{kind}\t{n}\t{}\t{}\t{}\t{}", r.x, r.y, r.width, r.height);
        }
        out
    }

    /// What the tour looks at to see that a step is done. A name and a value on each line.
    pub fn state(&self) -> String {
        let [bass, drums] = self.decks;
        let song = &self.song;
        let mut out = String::new();
        _ = writeln!(out, "running\t{}", self.playback.running);
        _ = writeln!(out, "machine\t{}", self.machine.name());
        _ = writeln!(out, "section\t{}", self.section().digit());
        _ = writeln!(out, "context\t{:?}", self.context());
        _ = writeln!(out, "control\t{}", self.selected_control().map_or(String::new(), |i| i.to_string()));
        let step = |m: usize| self.playback.step[m].map_or(String::new(), |s| s.to_string());
        _ = writeln!(out, "step\t{}", step(0));
        _ = writeln!(out, "drum_step\t{}", step(1));
        _ = writeln!(out, "bass\t{:?}", song.bass[bass.pattern]);
        _ = writeln!(out, "drums\t{:?}", song.drums[drums.pattern]);
        _ = writeln!(out, "locks\t{:?}", song.locks[bass.pattern]);
        _ = writeln!(out, "muted\t{:?}", song.voice_muted);
        for (k, value) in CONTROLS.iter().zip(song.knobs) {
            _ = writeln!(out, "{}\t{value}", k.key);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::COUNT;
    use crate::song::Song;
    use ratatui_core::buffer::Buffer;
    use ratatui_core::layout::Rect;

    #[test]
    fn the_catalog_has_every_control() {
        let text = catalog();
        // Tempo and shuffle belong to both machines
        assert_eq!(text.lines().filter(|l| l.starts_with("control\t")).count(), COUNT + 2);
        assert!(text.lines().all(|l| [4, 7].contains(&l.split('\t').count())));
    }

    #[test]
    fn every_control_has_a_spot_at_every_size() {
        for (width, height) in [(80, 24), (112, 34), (136, 34), (186, 50)] {
            for machine in Machine::ALL {
                let mut app = App::new(Song::default(), 1);
                app.machine = machine;
                crate::draw(&mut app, &mut Buffer::empty(Rect::new(0, 0, width, height)));
                let spots = app.spots();
                for i in crate::controls::all_controls(machine) {
                    let start = format!("control\t{i}\t");
                    assert!(spots.lines().any(|l| l.starts_with(&start)), "{i} at {width}x{height}");
                }
            }
        }
    }
}
