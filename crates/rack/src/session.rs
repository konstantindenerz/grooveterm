//! The session as TOML that can be read and edited by hand. Files are up to the host.

use crate::app::App;
use crate::controls::{CONTROLS, Machine};
use crate::engine::{Engine, Msg};
use crate::skin::Emblem;
use crate::song::*;
use panelkit::{Look, Palette};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct File {
    look: String,
    case: String,
    /// Key of the pinned control, empty for none
    pinned: Option<String>,
    /// `303` or `smiley` for each case
    badge: BTreeMap<String, String>,
    knobs: BTreeMap<String, i32>,
    bassline: Tracks<String>,
    drums: Tracks<BTreeMap<String, String>>,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Tracks<P> {
    pattern: usize,
    /// Pattern numbers from 1
    track: Vec<u8>,
    patterns: Vec<P>,
}

impl<P> Default for Tracks<P> {
    fn default() -> Self {
        Tracks { pattern: 1, track: vec![], patterns: vec![] }
    }
}

impl App {
    pub fn session(&self) -> String {
        let song = &self.song;
        let track = |m: Machine| song.chains[m as usize].as_slice().iter().map(|p| p + 1).collect();
        let pattern = |m: Machine| self.decks[m as usize].pattern + 1;
        let rows = |p: &DrumPattern| {
            let used = VOICES.iter().zip(p).filter(|(_, row)| **row != 0);
            used.map(|((short, _), row)| (short.to_string(), format_hits(*row))).collect()
        };
        let emblems = self.skin.cases().into_iter().zip(&self.skin.choice.emblems);
        let file = File {
            look: self.skin.choice.look.name().into(),
            case: self.skin.case_name().into(),
            pinned: Some(self.pinned.map_or("", |i| CONTROLS[i].key).into()),
            badge: emblems.map(|(case, e)| (case.into(), e.name().into())).collect(),
            knobs: CONTROLS.iter().zip(song.knobs).map(|(c, v)| (c.key.into(), v)).collect(),
            bassline: Tracks {
                pattern: pattern(Machine::Bass),
                track: track(Machine::Bass),
                patterns: song.bass.iter().map(format_bass).collect(),
            },
            drums: Tracks {
                pattern: pattern(Machine::Drums),
                track: track(Machine::Drums),
                patterns: song.drums.iter().map(rows).collect(),
            },
        };
        toml::to_string(&file).expect("a session is plain data")
    }

    /// Anything missing in the text keeps its start value.
    pub fn restore(&mut self, session: &str) -> Result<(), toml::de::Error> {
        let file: File = toml::from_str(session)?;

        let look = Look::ALL.into_iter().find(|l| l.name() == file.look);
        self.skin.choice.look = look.unwrap_or(self.skin.choice.look);
        self.skin.pick_case_named(&file.case);
        if let Some(key) = file.pinned {
            self.pinned = CONTROLS.iter().position(|c| c.key == key);
        }
        for (i, case) in self.skin.cases().into_iter().map(str::to_string).enumerate().collect::<Vec<_>>() {
            if let Some(emblem) = file.badge.get(&case).and_then(|name| Emblem::find(name)) {
                self.skin.choice.emblems[i] = emblem;
            }
        }
        let song = &mut self.song;
        for (c, value) in CONTROLS.iter().zip(&mut song.knobs) {
            if let Some(v) = file.knobs.get(c.key) {
                *value = (*v).clamp(c.min, c.max);
            }
        }
        for (pattern, text) in song.bass.iter_mut().zip(&file.bassline.patterns) {
            *pattern = parse_bass(text);
        }
        for (pattern, rows) in song.drums.iter_mut().zip(&file.drums.patterns) {
            *pattern = VOICES.map(|(short, _)| rows.get(short).map_or(0, |r| parse_hits(r)));
        }
        for (chain, track) in song.chains.iter_mut().zip([&file.bassline.track, &file.drums.track]) {
            if !track.is_empty() {
                let slots: Vec<u8> = track.iter().map(|p| p.saturating_sub(1)).collect();
                *chain = Chain::new(&slots);
            }
        }
        for (deck, pattern) in self.decks.iter_mut().zip([file.bassline.pattern, file.drums.pattern]) {
            deck.pattern = pattern.clamp(1, PATTERNS) - 1;
            deck.slot = deck.pattern;
        }
        Ok(())
    }

    /// Adds a case. Call this before the session is restored, which may ask for it.
    pub fn add_theme(&mut self, text: &str) -> Result<(), toml::de::Error> {
        self.skin.add(toml::from_str::<Palette>(text)?);
        Ok(())
    }

    /// Plays the session from the start without a sound card.
    pub fn render(&self, rate: u32, bars: u32) -> Vec<f32> {
        let seconds = bars as f64 * 240.0 / self.song.knobs[crate::controls::TEMPO] as f64;
        let mut engine = Engine::new(rate as f64, self.song);
        engine.handle(Msg::Run(self.decks.map(|d| d.pattern)));
        (0..(seconds * rate as f64) as usize).map(|_| engine.tick()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::CUTOFF;

    #[test]
    fn a_session_survives_saving_and_loading() {
        let mut app = App::new(Song::default(), 1);
        app.song.knobs[CUTOFF] = 7;
        app.song.bass[6] = parse_bass("5^as ~ 3_ -");
        app.song.drums[7][3] = 0b1001;
        app.song.chains[1] = Chain::new(&[4, 5]);
        app.skin.pick_case_named("c64");
        app.skin.toggle_emblem();
        app.skin.choice.look = Look::Blocks;
        app.decks[0].pattern = 6;
        app.pinned = None;

        let mut other = App::new(Song::default(), 1);
        other.restore(&app.session()).unwrap();
        assert_eq!(other.song, app.song);
        assert_eq!(other.skin.choice, app.skin.choice);
        assert_eq!(other.decks[0].pattern, 6);
        assert_eq!(other.pinned, None);
        app.pinned = Some(CUTOFF);
        other.restore(&app.session()).unwrap();
        assert_eq!(other.pinned, Some(CUTOFF));
    }

    #[test]
    fn an_empty_session_changes_nothing() {
        let mut app = App::new(Song::default(), 1);
        app.restore("").unwrap();
        assert_eq!(app.song, Song::default());
        assert!(app.pinned.is_some());
    }
}
