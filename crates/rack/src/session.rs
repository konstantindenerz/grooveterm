//! The session as TOML that can be read and edited by hand. Files are up to the host.

use crate::app::App;
use crate::controls::{ACCENT_ALL, CONTROLS, Machine};
use crate::engine::{Engine, Msg, from_first_curves};
use crate::skin::{Choice, Emblem};
use crate::song::*;
use panelkit::{Look, Palette};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use toml::Spanned;

/// Files without this number hold knob positions from before the curves followed an x0xb0x
const CURVES: u32 = 2;

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct File {
    curves: u32,
    look: String,
    case: String,
    /// Key of the pinned control, empty for none
    pinned: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    muted: Vec<Part>,
    /// Plays every note of the bassline with an accent
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    accent_all: bool,
    /// `number`, `smiley` or `evil` for each case
    badge: BTreeMap<String, String>,
    knobs: BTreeMap<String, i32>,
    bassline: Tracks<Spanned<String>>,
    drums: Tracks<BTreeMap<Voice, Hits>>,
    #[serde(flatten, skip_serializing)]
    unknown: Unknown,
}

/// Keys of a file that this version does not read. A newer one may have written them
type Unknown = BTreeMap<String, IgnoredAny>;

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Tracks<P> {
    pattern: usize,
    /// Pattern numbers from 1
    track: Vec<u8>,
    /// Last step of each pattern, 16 if missing
    lengths: Vec<usize>,
    /// Numbers of the patterns with three steps to the beat
    #[serde(skip_serializing_if = "Vec::is_empty")]
    triplets: Vec<usize>,
    patterns: Vec<P>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    locks: Vec<Lock>,
    #[serde(flatten, skip_serializing)]
    unknown: Unknown,
}

/// Knob positions of one step. Pattern and step count from 1
#[derive(Serialize, Deserialize)]
struct Lock {
    pattern: usize,
    step: usize,
    #[serde(flatten)]
    knobs: BTreeMap<String, i32>,
}

// Texts with a meaning get types of their own, so a mistake is reported with its line

#[derive(Serialize, Deserialize, Clone)]
#[serde(try_from = "String", into = "String")]
struct Hits(u16);

impl TryFrom<String> for Hits {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        read_hits(&text).map(Hits)
    }
}

impl From<Hits> for String {
    fn from(hits: Hits) -> String {
        format_hits(hits.0)
    }
}

/// Short name of a drum
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[serde(try_from = "String", into = "String")]
struct Voice(String);

impl TryFrom<String> for Voice {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        if VOICES.iter().any(|(short, _)| *short == text) {
            Ok(Voice(text))
        } else {
            Err(format!("{text:?} is no drum"))
        }
    }
}

impl From<Voice> for String {
    fn from(voice: Voice) -> String {
        voice.0
    }
}

/// What can be muted: `bassline`, `drums` or a single drum
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(try_from = "String", into = "String")]
enum Part {
    Machine(Machine),
    Voice(Voice),
}

const MACHINES: [&str; 2] = ["bassline", "drums"];

impl TryFrom<String> for Part {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        match Machine::ALL.into_iter().find(|m| MACHINES[*m as usize] == text) {
            Some(machine) => Ok(Part::Machine(machine)),
            None => Voice::try_from(text).map(Part::Voice),
        }
    }
}

impl From<Part> for String {
    fn from(part: Part) -> String {
        match part {
            Part::Machine(machine) => MACHINES[machine as usize].into(),
            Part::Voice(voice) => voice.into(),
        }
    }
}

/// Everything a session file holds, cheap to compare. Tells if there is something to save.
#[derive(Clone, PartialEq)]
pub struct Snapshot {
    song: Song,
    choice: Choice,
    pinned: Option<usize>,
    /// `None` for a machine that follows its chain, moving on is not a change
    patterns: [Option<usize>; 2],
}

impl<P> Default for Tracks<P> {
    fn default() -> Self {
        Tracks {
            pattern: 1,
            track: vec![],
            lengths: vec![],
            triplets: vec![],
            patterns: vec![],
            locks: vec![],
            unknown: Unknown::new(),
        }
    }
}

impl File {
    /// The keys that nothing reads, with the table they are in.
    fn ignored(&self) -> Vec<String> {
        let is_knob = |key: &str| CONTROLS.iter().enumerate().any(|(i, c)| c.key == key && i != ACCENT_ALL);
        let is_lock = |key: &str| LOCKABLE.iter().any(|i| CONTROLS[*i].key == key);
        let mut locks: Vec<_> = self.bassline.locks.iter().flat_map(|lock| lock.knobs.keys()).collect();
        locks.sort();
        locks.dedup();
        let top = self.unknown.keys().map(|key| ("", key));
        let knobs = self.knobs.keys().filter(|key| !is_knob(key)).map(|key| ("knobs.", key));
        let bassline = self.bassline.unknown.keys().map(|key| ("bassline.", key));
        let locks = locks.into_iter().filter(|key| !is_lock(key)).map(|key| ("bassline.locks.", key));
        let drums = self.drums.unknown.keys().map(|key| ("drums.", key));
        let all = top.chain(knobs).chain(bassline).chain(locks).chain(drums);
        let mut ignored: Vec<_> = all.map(|(table, key)| format!("{table}{key}")).collect();
        // Only the bassline has them
        if !self.drums.locks.is_empty() {
            ignored.push("drums.locks".into());
        }
        ignored
    }
}

/// One line for the screen about the keys of a session that were ignored, `None` if there are none.
pub fn ignored_notice(file: &str, keys: &[String]) -> Option<String> {
    let first = keys.first()?;
    Some(match keys.len() - 1 {
        0 => format!("{file}: {first} is not known and was ignored."),
        more => format!("{file}: {first} and {more} more are not known and were ignored."),
    })
}

impl App {
    pub fn session(&self) -> String {
        let song = &self.song;
        let track = |m: Machine| song.chains[m as usize].as_slice().iter().map(|p| p + 1).collect();
        let pattern = |m: Machine| self.decks[m as usize].pattern + 1;
        let rows = |p: &DrumPattern| {
            let used = VOICES.iter().zip(p).filter(|(_, row)| **row != 0);
            used.map(|((short, _), row)| (Voice(short.to_string()), Hits(*row))).collect()
        };
        let lengths = |m: Machine| song.timing[m as usize].iter().map(|t| t.steps).collect();
        let triplets = |m: Machine| {
            let timing = song.timing[m as usize].iter().enumerate();
            timing.filter(|(_, t)| t.triplets).map(|(i, _)| i + 1).collect()
        };
        let mut locks = vec![];
        for (p, steps) in song.locks.iter().enumerate() {
            for (s, step) in steps.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
                let knobs = step.iter().map(|(i, v)| (CONTROLS[i].key.into(), v)).collect();
                locks.push(Lock { pattern: p + 1, step: s + 1, knobs });
            }
        }
        let machines = Machine::ALL.into_iter().filter(|m| song.machine_muted[*m as usize]);
        let voices = VOICES.iter().zip(song.voice_muted).filter(|(_, muted)| *muted);
        let muted =
            machines.map(Part::Machine).chain(voices.map(|((s, _), _)| Part::Voice(Voice(s.to_string()))));
        let emblems = self.skin.cases().into_iter().zip(&self.skin.choice.emblems);
        let file = File {
            curves: CURVES,
            look: self.skin.choice.look.name().into(),
            case: self.skin.case_to_save().into(),
            pinned: Some(self.pinned.map_or("", |i| CONTROLS[i].key).into()),
            muted: muted.collect(),
            accent_all: song.accents_all(),
            badge: emblems.map(|(case, e)| (case.into(), e.name().into())).collect(),
            knobs: (0..CONTROLS.len())
                .filter(|i| *i != ACCENT_ALL)
                .map(|i| (CONTROLS[i].key.into(), song.knobs[i]))
                .collect(),
            bassline: Tracks {
                pattern: pattern(Machine::Bass),
                track: track(Machine::Bass),
                lengths: lengths(Machine::Bass),
                triplets: triplets(Machine::Bass),
                patterns: song.bass.iter().map(|p| Spanned::new(0..0, format_bass(p))).collect(),
                locks,
                unknown: Unknown::new(),
            },
            drums: Tracks {
                pattern: pattern(Machine::Drums),
                track: track(Machine::Drums),
                lengths: lengths(Machine::Drums),
                triplets: triplets(Machine::Drums),
                patterns: song.drums.iter().map(rows).collect(),
                locks: vec![],
                unknown: Unknown::new(),
            },
            unknown: Unknown::new(),
        };
        toml::to_string(&file).expect("a session is plain data")
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            song: self.song,
            choice: self.skin.choice.clone(),
            pinned: self.pinned,
            patterns: Machine::ALL
                .map(|m| (!self.song.in_track_mode(m)).then_some(self.decks[m as usize].pattern)),
        }
    }

    /// A text with mistakes changes nothing. Anything missing keeps its start value. Returns the
    /// keys that are not known, with the table they are in. They are left out, so a session from a
    /// newer version still loads.
    pub fn restore(&mut self, session: &str) -> Result<Vec<String>, String> {
        let file: File = toml::from_str(session).map_err(|e| e.to_string())?;
        let ignored = file.ignored();
        // Within a list the parser only knows the line where the list starts
        let line = |text: &Spanned<String>| session[..text.span().start].matches('\n').count() + 1;
        let bass = file.bassline.patterns.iter().enumerate().map(|(i, text)| {
            read_bass(text.get_ref()).map_err(|e| format!("line {}, pattern {}: {e}", line(text), i + 1))
        });
        let bass = bass.collect::<Result<Vec<_>, _>>()?;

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
        let position = |i: usize, value: i32| {
            let value = value.clamp(CONTROLS[i].min, CONTROLS[i].max);
            if file.curves < CURVES { from_first_curves(i, value) } else { value }
        };
        let song = &mut self.song;
        song.machine_muted = Machine::ALL.map(|m| file.muted.contains(&Part::Machine(m)));
        song.voice_muted =
            VOICES.map(|(short, _)| file.muted.contains(&Part::Voice(Voice(short.to_string()))));
        song.knobs[ACCENT_ALL] = file.accent_all.into();
        for (i, value) in song.knobs.iter_mut().enumerate().filter(|(i, _)| *i != ACCENT_ALL) {
            if let Some(v) = file.knobs.get(CONTROLS[i].key) {
                *value = position(i, *v);
            }
        }
        for (pattern, notes) in song.bass.iter_mut().zip(bass) {
            *pattern = notes;
        }
        for (pattern, rows) in song.drums.iter_mut().zip(&file.drums.patterns) {
            *pattern = VOICES.map(|(short, _)| rows.get(&Voice(short.to_string())).map_or(0, |hits| hits.0));
        }
        let timing =
            [(&file.bassline.lengths, &file.bassline.triplets), (&file.drums.lengths, &file.drums.triplets)];
        for (patterns, (lengths, triplets)) in song.timing.iter_mut().zip(timing) {
            for (i, timing) in patterns.iter_mut().enumerate() {
                timing.steps = lengths.get(i).map_or(STEPS, |n| (*n).clamp(1, STEPS));
                timing.triplets = triplets.contains(&(i + 1));
            }
        }
        for lock in &file.bassline.locks {
            let steps = song.locks.get_mut(lock.pattern.wrapping_sub(1));
            let Some(step) = steps.and_then(|s| s.get_mut(lock.step.wrapping_sub(1))) else { continue };
            for i in LOCKABLE {
                if let Some(v) = lock.knobs.get(CONTROLS[i].key) {
                    step.set(i, position(i, *v));
                }
            }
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
        self.changed();
        Ok(ignored)
    }

    /// Adds a case. Call this before the session is restored, which may ask for it.
    pub fn add_theme(&mut self, text: &str) -> Result<(), toml::de::Error> {
        self.skin.add(toml::from_str::<Palette>(text)?);
        Ok(())
    }

    /// Plays the session from the start without a sound card. With `only` the other machine is
    /// silent, as if it were muted.
    pub fn render(&self, rate: u32, bars: u32, only: Option<Machine>) -> Vec<f32> {
        let mut song = self.song;
        if let Some(machine) = only {
            song.machine_muted[machine.other() as usize] = true;
        }
        let seconds = bars as f64 * 240.0 / song.knobs[crate::controls::TEMPO] as f64;
        let mut engine = Engine::new(rate as f64, song);
        engine.handle(Msg::Run(self.decks.map(|d| d.pattern)));
        (0..(seconds * rate as f64) as usize).map(|_| engine.tick()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::{CUTOFF, start_values};

    #[test]
    fn a_session_survives_saving_and_loading() {
        let mut app = App::new(Song::default(), 1);
        app.song.knobs[CUTOFF] = 7;
        app.song.bass[6] = parse_bass("5^as ~ 3_ -");
        app.song.drums[7][3] = 0b1001;
        app.song.timing[0][6] = Timing { steps: 7, triplets: false };
        app.song.timing[1][7] = Timing { steps: 12, triplets: true };
        app.song.locks[6][2].set(CUTOFF, 88);
        app.song.locks[6][2].set(crate::controls::RESO, 0);
        app.song.chains[1] = Chain::new(&[4, 5]);
        app.skin.pick_case_named("c64");
        app.skin.pick_emblem(Emblem::Evil);
        app.skin.choice.look = Look::Blocks;
        app.decks[0].pattern = 6;
        app.pinned = None;
        app.song.machine_muted = [true, false];
        app.song.voice_muted[8] = true;
        app.song.knobs[ACCENT_ALL] = 1;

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
    fn a_stem_holds_one_machine_alone() {
        let app = App::new(Song::default(), 1);
        let mix = app.render(48000, 1, None);
        let stems = Machine::ALL.map(|m| app.render(48000, 1, Some(m)));
        // One bar at 128 beats per minute
        assert_eq!(mix.len(), 90000);
        for (m, stem) in stems.iter().enumerate() {
            assert_eq!(stem.len(), mix.len());
            assert!(stem.iter().any(|y| y.abs() > 0.05) && stem != &mix);
            let mut muted = App::new(Song::default(), 1);
            muted.song.machine_muted[1 - m] = true;
            assert!(stem == &muted.render(48000, 1, None));
        }
    }

    #[test]
    fn the_export_differs_from_cut_off_values_by_one_at_most() {
        let samples = App::new(Song::default(), 1).render(48000, 2, None);
        let path = std::env::temp_dir().join(format!("grooveterm-rounding-{}.wav", std::process::id()));
        crate::wav::write(&path, 48000, 16, &samples).unwrap();
        let wav = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let written = wav[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as i32);
        let cut = samples.iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16 as i32);
        let off: Vec<i32> = written.zip(cut).map(|(new, old)| (new - old).abs()).collect();
        assert_eq!(off.len(), samples.len());
        assert_eq!(off.iter().max(), Some(&1));
    }

    #[test]
    fn a_session_without_lengths_and_locks_still_loads() {
        let old = "[bassline]\npattern = 2\ntrack = [1, 2]\npatterns = [\"5 - 3a\"]\n\n\
                   [drums]\npattern = 1\n\n[[drums.patterns]]\nBD = \"x...x...x...x...\"\n";
        let mut app = App::new(Song::default(), 1);
        app.restore(old).unwrap();
        assert_eq!(app.song.bass[0], parse_bass("5 - 3a"));
        assert_eq!(app.song.drums[0][BD], 0x1111);
        assert_eq!((app.song.machine_muted, app.song.voice_muted), ([false; 2], [false; VOICES.len()]));
        assert_eq!(app.song.timing, Song::default().timing);
        assert_eq!(app.song.locks, Song::default().locks);
    }

    #[test]
    fn a_session_loaded_while_it_runs_is_heard() {
        use crate::app::{Position, Sound};
        use std::{cell::RefCell, rc::Rc};
        struct Ear(Rc<RefCell<Option<i32>>>);
        impl Sound for Ear {
            fn send(&mut self, msg: Msg) -> bool {
                if let Msg::Song(song) = msg {
                    *self.0.borrow_mut() = Some(song.knobs[CUTOFF]);
                }
                true
            }
            fn position(&self) -> Option<Position> {
                None
            }
            fn read(&mut self, _: &mut Vec<f32>) {}
        }
        let heard = Rc::new(RefCell::new(None));
        let mut app = App::new(Song::default(), 1);
        app.connect(Box::new(Ear(heard.clone())));
        app.restore("curves = 2\n[knobs]\ncutoff = 7\n").unwrap();
        app.sync(std::time::Duration::from_millis(30));
        assert_eq!(*heard.borrow(), Some(7));
    }

    #[test]
    fn an_old_session_moves_its_knobs_to_the_new_curves() {
        let old = "[knobs]\ncutoff = 42\nenvelope = 80\nreso = 92\ndrive = 50\ndecay = 78\n\n\
                   [[bassline.locks]]\npattern = 1\nstep = 1\ncutoff = 42\n";
        let mut app = App::new(Song::default(), 1);
        app.restore(old).unwrap();
        // These were the start values, and they still are
        assert_eq!(app.song.knobs, start_values());
        assert_eq!(app.song.locks[0][0].get(CUTOFF), Some(start_values()[CUTOFF]));

        // Once saved, the positions stay where they are
        let mut again = App::new(Song::default(), 1);
        again.restore(&app.session()).unwrap();
        assert_eq!(again.song, app.song);
    }

    #[test]
    fn wrong_numbers_in_a_session_do_no_harm() {
        let text = "[bassline]\nlengths = [0, 99]\ntriplets = [77]\n\n\
                    [[bassline.locks]]\npattern = 0\nstep = 40\ncutoff = 5\n\n\
                    [[bassline.locks]]\npattern = 1\nstep = 1\ncutoff = 500\nvolume = 3\n";
        let mut app = App::new(Song::default(), 1);
        app.restore(text).unwrap();
        assert_eq!((app.song.timing[0][0].steps, app.song.timing[0][1].steps), (1, STEPS));
        assert_eq!(app.song.locks[0][0].iter().collect::<Vec<_>>(), [(CUTOFF, 99)]);
    }

    #[test]
    fn a_mistake_is_reported_with_its_line_and_changes_nothing() {
        let cases = [
            ("[bassline]\npatterns = [\n  \"0 1\",\n  \"0 H 3\",\n]\n", "line 4", "\"H\" is no step"),
            ("[[drums.patterns]]\nBD = \"x...\"\nSD = \"..o.\"\n", "line 3", "'o' is no drum step"),
            ("[[drums.patterns]]\nBD = \"x...\"\nSN = \"..x.\"\n", "line 3", "\"SN\" is no drum"),
            ("look = \"line\"\nmuted = [\"BD\", \"bass\"]\n", "line 2", "\"bass\" is no drum"),
        ];
        for (text, line, reason) in cases {
            let mut app = App::new(Song::default(), 1);
            let error = app.restore(text).unwrap_err();
            assert!(error.contains(line) && error.contains(reason), "{error}");
            assert_eq!(app.song, Song::default());
        }
    }

    #[test]
    fn keys_that_are_not_known_are_named_and_the_rest_loads() {
        let text = "curves = 2\ncutoff = 3\nmade = 2026-12-31T10:00:00Z\n\n\
                    [knobs]\ncutof = 30\nreso = 12\naccent_all = 1\n\n\
                    [bassline]\npattern = 2\nswing = 4\n\n\
                    [[bassline.locks]]\npattern = 1\nstep = 1\ncutoff = 5\nvolume = 3\n\n\
                    [[bassline.scenes]]\nname = \"a\"\n\n\
                    [drums]\nfills = [1, 2]\n\n\
                    [[drums.locks]]\npattern = 1\nstep = 1\ncutoff = 5\n\n\
                    [future]\nlist = [{ a = 1 }]\n";
        let mut app = App::new(Song::default(), 1);
        let ignored = app.restore(text).unwrap();
        let expected = [
            "cutoff",
            "future",
            "made",
            "knobs.accent_all",
            "knobs.cutof",
            "bassline.scenes",
            "bassline.swing",
            "bassline.locks.volume",
            "drums.fills",
            "drums.locks",
        ];
        assert_eq!(ignored, expected);
        assert_eq!((app.song.knobs[crate::controls::RESO], app.decks[0].pattern), (12, 1));
        assert_eq!(app.song.locks[0][0].iter().collect::<Vec<_>>(), [(CUTOFF, 5)]);
        assert_eq!(app.song.knobs[CUTOFF], start_values()[CUTOFF]);
    }

    #[test]
    fn a_saved_session_has_no_keys_that_are_not_known() {
        let mut app = App::new(Song::default(), 1);
        app.song.timing[0][6] = Timing { steps: 7, triplets: true };
        app.song.timing[1][7] = Timing { steps: 12, triplets: true };
        for control in LOCKABLE {
            app.song.locks[6][2].set(control, 1);
        }
        app.song.machine_muted = [true, true];
        app.song.voice_muted = [true; VOICES.len()];
        app.song.knobs[ACCENT_ALL] = 1;
        let mut other = App::new(Song::default(), 1);
        assert_eq!(other.restore(&app.session()).unwrap(), Vec::<String>::new());
        assert_eq!(other.song, app.song);
    }

    #[test]
    fn the_notice_names_the_first_key_and_counts_the_rest() {
        let keys = ["knobs.cutof", "future", "made"].map(String::from);
        assert_eq!(ignored_notice("session.toml", &[]), None);
        assert_eq!(
            ignored_notice("session.toml", &keys[..1]).unwrap(),
            "session.toml: knobs.cutof is not known and was ignored."
        );
        assert_eq!(
            ignored_notice("session.toml", &keys).unwrap(),
            "session.toml: knobs.cutof and 2 more are not known and were ignored."
        );
    }

    #[test]
    fn a_theme_that_is_gone_stays_in_the_session() {
        let mut app = App::new(Song::default(), 1);
        app.restore("case = \"mint\"").unwrap();
        assert_eq!(app.skin.case_name(), "modded");
        assert!(app.session().contains("case = \"mint\""));
        app.skin.pick_case_named("yellow");
        assert!(app.session().contains("case = \"yellow\""));
    }

    #[test]
    fn following_a_track_is_not_a_change() {
        let mut app = App::new(Song::default(), 1);
        let before = app.snapshot();
        app.decks[0].pattern = 1;
        assert!(app.snapshot() != before);
        app.song.knobs[crate::controls::MODE] = 1;
        let before = app.snapshot();
        app.decks[0].pattern = 2;
        assert!(app.snapshot() == before);
        app.song.voice_muted[3] = true;
        assert!(app.snapshot() != before);
    }

    #[test]
    fn an_empty_session_changes_nothing() {
        let mut app = App::new(Song::default(), 1);
        app.restore("").unwrap();
        assert_eq!(app.song, Song::default());
        assert!(app.pinned.is_some());
    }
}
