//! The session as a TOML file that can be read and edited by hand.

use crate::app::App;
use crate::controls::CONTROLS;
use crate::song::*;
use crate::ui::theme::{Badge, Case, Look};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct File {
    look: String,
    case: String,
    /// `303` or `smiley` for each case
    badge: BTreeMap<String, String>,
    knobs: BTreeMap<String, i32>,
    bassline: Machine<String>,
    drums: Machine<BTreeMap<String, String>>,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Machine<P> {
    pattern: usize,
    /// Pattern numbers from 1
    track: Vec<u8>,
    patterns: Vec<P>,
}

impl<P> Default for Machine<P> {
    fn default() -> Self {
        Machine { pattern: 1, track: vec![], patterns: vec![] }
    }
}

pub fn default_path() -> Option<PathBuf> {
    let config = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let base = config.or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".config")))?;
    Some(base.join("303-clone/session.toml"))
}

pub fn save(app: &App, path: &Path) -> Result<(), Box<dyn Error>> {
    let song = &app.song;
    let track = |m: usize| song.chains[m].as_slice().iter().map(|p| p + 1).collect();
    let rows = |p: &DrumPattern| {
        let used = VOICES.iter().zip(p).filter(|(_, row)| **row != 0);
        used.map(|((short, _), row)| (short.to_string(), format_hits(*row))).collect()
    };
    let file = File {
        look: app.look.name().into(),
        case: app.case.name().into(),
        badge: Case::ALL.iter().map(|c| (c.name().into(), app.badges[*c as usize].name().into())).collect(),
        knobs: CONTROLS.iter().zip(song.knobs).map(|(c, v)| (c.key.into(), v)).collect(),
        bassline: Machine {
            pattern: app.decks[BASS].pattern + 1,
            track: track(BASS),
            patterns: song.bass.iter().map(format_bass).collect(),
        },
        drums: Machine {
            pattern: app.decks[DRUMS].pattern + 1,
            track: track(DRUMS),
            patterns: song.drums.iter().map(rows).collect(),
        },
    };
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    // A crash while writing must not cost the old session
    let draft = path.with_extension("tmp");
    fs::write(&draft, toml::to_string(&file)?)?;
    fs::rename(draft, path)?;
    Ok(())
}

/// Anything missing in the file keeps its start value. A missing file is not an error.
pub fn load(app: &mut App, path: &Path) -> Result<(), Box<dyn Error>> {
    let text = match fs::read_to_string(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        text => text?,
    };
    let file: File = toml::from_str(&text)?;

    app.look = Look::ALL.into_iter().find(|l| l.name() == file.look).unwrap_or(app.look);
    app.case = Case::ALL.into_iter().find(|c| c.name() == file.case).unwrap_or(app.case);
    for case in Case::ALL {
        match file.badge.get(case.name()).map(String::as_str) {
            Some("303") => app.badges[case as usize] = Badge::Digits,
            Some("smiley") => app.badges[case as usize] = Badge::Smiley,
            _ => {}
        }
    }
    let song = &mut app.song;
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
    let tracks = [&file.bassline.track, &file.drums.track];
    for (chain, track) in song.chains.iter_mut().zip(tracks) {
        if !track.is_empty() {
            let slots: Vec<u8> = track.iter().map(|p| p.saturating_sub(1)).collect();
            *chain = Chain::new(&slots);
        }
    }
    for (deck, pattern) in app.decks.iter_mut().zip([file.bassline.pattern, file.drums.pattern]) {
        deck.pattern = pattern.clamp(1, PATTERNS) - 1;
        deck.slot = deck.pattern;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::CUTOFF;

    #[test]
    fn a_session_survives_saving_and_loading() {
        let path = env::temp_dir().join(format!("303-clone-test-{}.toml", std::process::id()));
        let mut app = App::new(Song::default());
        app.song.knobs[CUTOFF] = 7;
        app.song.bass[6] = parse_bass("5^as ~ 3_ -");
        app.song.drums[7][3] = 0b1001;
        app.song.chains[DRUMS] = Chain::new(&[4, 5]);
        app.badges[Case::C64 as usize] = Badge::Smiley;
        app.look = Look::Blocks;
        app.decks[BASS].pattern = 6;
        save(&app, &path).unwrap();

        let mut other = App::new(Song::default());
        load(&mut other, &path).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(other.song, app.song);
        assert_eq!(other.badges, app.badges);
        assert_eq!(other.look, Look::Blocks);
        assert_eq!(other.decks[BASS].pattern, 6);
    }

    #[test]
    fn a_missing_file_is_fine() {
        let mut app = App::new(Song::default());
        load(&mut app, Path::new("/does/not/exist.toml")).unwrap();
        assert_eq!(app.song, Song::default());
    }
}
