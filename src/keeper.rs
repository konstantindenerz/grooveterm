//! Keeps the session on disk while the program runs. Nobody should lose a pattern to a closed window.

use crate::files::{self, Trouble};
use rack::{App, Snapshot};
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Saved after this long without another change
const QUIET: Duration = Duration::from_secs(2);
/// Saved at the latest after this long, and tried again if it failed
const LIMIT: Duration = Duration::from_secs(10);

pub struct Keeper {
    /// `None` if there is no home folder
    path: Option<PathBuf>,
    /// What the file holds as far as this program knows, `None` if there is no file
    known: Option<String>,
    saved: Snapshot,
    seen: Snapshot,
    /// First and last change since the last save
    since: Option<(Duration, Duration)>,
    not_before: Duration,
    writer: Option<Writer>,
    trouble: Option<Trouble>,
}

/// Disks can be slow, so the file is written beside the interface.
struct Writer {
    snapshot: Snapshot,
    text: String,
    result: JoinHandle<Result<(), Trouble>>,
}

impl Keeper {
    /// Call after the session was loaded. `known` is what the file held.
    pub fn new(app: &App, path: Option<PathBuf>, known: Option<String>) -> Self {
        let trouble = match &path {
            Some(path) => files::check_session(path).err().map(Trouble::from),
            None => Some(no_place()),
        };
        let now = app.snapshot();
        Keeper {
            path,
            known,
            saved: now.clone(),
            seen: now,
            since: None,
            not_before: Duration::ZERO,
            writer: None,
            trouble,
        }
    }

    fn name(&self) -> String {
        let name = self.path.as_deref().and_then(Path::file_name);
        name.map_or("the session".into(), |n| n.display().to_string())
    }

    /// Stands on the screen for as long as the session cannot be saved.
    pub fn warning(&self) -> Option<String> {
        Some(match self.trouble.as_ref()? {
            Trouble::Changed => format!("{} was changed elsewhere. Ctrl+S replaces it.", self.name()),
            Trouble::Failed(why) => format!("Cannot save {}: {why}", self.name()),
        })
    }

    /// Call before each frame. Saves if something changed and has settled.
    pub fn tick(&mut self, app: &App, now: Duration) {
        if self.writer.as_ref().is_some_and(|w| w.result.is_finished()) {
            self.finish();
            if self.trouble.is_some() {
                self.not_before = now + LIMIT;
            }
        }
        let current = app.snapshot();
        if current != self.seen {
            self.seen = current;
            self.since = Some((self.since.map_or(now, |(first, _)| first), now));
        }
        if self.writer.is_some() || now < self.not_before {
            return;
        }
        if self.seen == self.saved {
            self.since = None;
            return;
        }
        let (first, last) = *self.since.get_or_insert((now, now));
        if now - last < QUIET && now - first < LIMIT {
            return;
        }
        let Some(path) = self.path.clone() else { return };
        let (text, known) = (app.session(), self.known.clone());
        let copy = text.clone();
        let result = thread::spawn(move || files::save_session(&path, &copy, known.as_deref()));
        self.writer = Some(Writer { snapshot: self.seen.clone(), text, result });
        self.since = None;
    }

    /// Waits for the file being written, if there is one.
    fn finish(&mut self) {
        let Some(writer) = self.writer.take() else { return };
        match writer.result.join() {
            Ok(result) => self.note(result, writer.snapshot, writer.text),
            Err(_) => self.trouble = Some(Trouble::Failed("writing broke off".into())),
        }
    }

    fn note(&mut self, result: Result<(), Trouble>, snapshot: Snapshot, text: String) {
        self.trouble = result.err();
        if self.trouble.is_none() {
            self.saved = snapshot;
            self.known = Some(text);
        }
    }

    fn write(&mut self, app: &App) -> Result<(), Trouble> {
        self.finish();
        let text = app.session();
        let result = match &self.path {
            Some(path) => files::save_session(path, &text, self.known.as_deref()),
            None => Err(no_place()),
        };
        self.note(result.clone(), app.snapshot(), text);
        result
    }

    /// The save key. Returns what to tell. A version from elsewhere is replaced, but kept as a copy.
    pub fn save(&mut self, app: &App) -> String {
        let mut result = self.write(app);
        let mut copy = None;
        if let (Err(Trouble::Changed), Some(path)) = (&result, self.path.clone()) {
            match files::back_up(&path) {
                Ok(backup) => {
                    copy = backup;
                    self.known = copy.as_ref().and_then(|c| std::fs::read_to_string(c).ok());
                    result = self.write(app);
                }
                Err(e) => result = Err(e.into()),
            }
        }
        let copy = copy.as_deref().and_then(Path::file_name).map(|n| n.display().to_string());
        match (result, copy) {
            (Ok(()), None) => format!("Saved {}.", self.name()),
            (Ok(()), Some(copy)) => format!("Saved. The other version is in {copy}."),
            (Err(why), _) => format!("Not saved: {why}"),
        }
    }

    /// Saves before the program ends. An error tells why it should not end yet.
    pub fn close(&mut self, app: &App) -> Result<(), String> {
        self.finish();
        if app.snapshot() == self.saved {
            return Ok(());
        }
        self.write(app).map_err(|trouble| match trouble {
            Trouble::Changed => {
                format!("{} was changed elsewhere. Ctrl+S replaces it, q keeps both.", self.name())
            }
            Trouble::Failed(why) => format!("Not saved: {why}. Ctrl+S retries, q quits and keeps a copy."),
        })
    }

    /// The program ends in any case. If the session cannot go into its file, it goes elsewhere, and the
    /// text to print says where.
    pub fn leave(&mut self, app: &App) -> Option<String> {
        self.close(app).err()?;
        let why = self.trouble.as_ref().map(Trouble::to_string).unwrap_or_default();
        let text = app.session();
        Some(match files::rescue_session(self.path.as_deref(), &text) {
            Some(copy) => format!(
                "{} was not saved: {why}\nYour session is in {copy}. To go on with it:\n\n    \
                 grooveterm --session '{copy}'",
                self.name(),
                copy = copy.display()
            ),
            None => format!("The session could not be saved anywhere: {why}\nHere it is:\n\n{text}"),
        })
    }
}

fn no_place() -> Trouble {
    Trouble::Failed("no home folder, start with --session FILE".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::tests::folder;
    use rack::{Key, Song};
    use std::fs;

    const fn seconds(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    fn open(path: &Path) -> (App, Keeper) {
        let mut app = App::new(Song::default(), 1);
        let (known, _) = files::load_session(&mut app, path).unwrap();
        let keeper = Keeper::new(&app, Some(path.into()), known);
        (app, keeper)
    }

    /// Lets the writer end, as if time went by between two frames.
    fn tick(keeper: &mut Keeper, app: &App, now: Duration) {
        keeper.tick(app, now);
        while keeper.writer.as_ref().is_some_and(|w| !w.result.is_finished()) {
            thread::sleep(Duration::from_millis(1));
        }
        keeper.tick(app, now);
    }

    fn cutoff(path: &Path) -> i32 {
        let (app, _) = open(path);
        app.song.knobs[rack::controls::CUTOFF]
    }

    #[test]
    fn changes_are_saved_once_they_settle() {
        let path = folder("settle").join("s.toml");
        let (mut app, mut keeper) = open(&path);
        tick(&mut keeper, &app, seconds(60));
        assert!(!path.exists(), "nothing changed yet");
        app.key(Key::Up);
        tick(&mut keeper, &app, seconds(61));
        assert!(!path.exists(), "more changes may follow");
        tick(&mut keeper, &app, seconds(63));
        assert_eq!(cutoff(&path), app.song.knobs[rack::controls::CUTOFF]);

        fs::remove_file(&path).unwrap();
        tick(&mut keeper, &app, seconds(100));
        assert!(!path.exists(), "nothing changed since");
    }

    #[test]
    fn a_long_sweep_is_saved_on_the_way() {
        let path = folder("sweep").join("s.toml");
        let (mut app, mut keeper) = open(&path);
        for s in 0..=10 {
            assert!(!path.exists());
            app.key(Key::Up);
            tick(&mut keeper, &app, seconds(s));
        }
        assert!(path.exists());
    }

    #[test]
    fn quitting_without_changes_leaves_the_file_alone() {
        let path = folder("untouched").join("s.toml");
        let text = "# my notes\n[knobs]\ncutoff = 7\n";
        fs::write(&path, text).unwrap();
        let (mut app, mut keeper) = open(&path);
        assert_eq!(keeper.leave(&app), None);
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
        app.key(Key::Up);
        assert_eq!(keeper.leave(&app), None);
        assert_eq!(cutoff(&path), 8);
    }

    #[test]
    fn a_file_changed_elsewhere_is_replaced_only_on_demand() {
        let dir = folder("elsewhere");
        let path = dir.join("s.toml");
        let (mut app, mut keeper) = open(&path);
        app.key(Key::Up);
        fs::write(&path, "[knobs]\ncutoff = 7\n").unwrap();
        tick(&mut keeper, &app, seconds(1));
        tick(&mut keeper, &app, seconds(5));
        assert_eq!(cutoff(&path), 7);
        assert!(keeper.warning().unwrap().contains("changed elsewhere"));
        assert!(keeper.close(&app).is_err());
        let told = keeper.leave(&app).unwrap();
        let copy = fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).find(|p| *p != path).unwrap();
        assert!(told.contains(copy.to_str().unwrap()), "{told}");
        assert_eq!((cutoff(&path), cutoff(&copy)), (7, app.song.knobs[rack::controls::CUTOFF]));
        fs::remove_file(copy).unwrap();

        let answer = keeper.save(&app);
        assert!(answer.starts_with("Saved. The other version is in s."), "{answer}");
        assert_eq!(cutoff(&path), app.song.knobs[rack::controls::CUTOFF]);
        assert_eq!(keeper.warning(), None);
        assert_eq!(keeper.close(&app), Ok(()));
        let files: Vec<_> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).collect();
        let copy = files.iter().find(|p| **p != path).unwrap();
        assert_eq!((files.len(), cutoff(copy)), (2, 7));
    }

    #[test]
    fn a_session_that_cannot_be_saved_goes_elsewhere() {
        // A file where the folder should be fails for every user, even for root
        let dir = folder("blocked");
        fs::write(dir.join("block"), "").unwrap();
        let mut app = App::new(Song::default(), 1);
        let mut keeper = Keeper::new(&app, Some(dir.join("block/s.toml")), None);
        assert!(keeper.warning().unwrap().starts_with("Cannot save s.toml"));
        assert_eq!(keeper.leave(&app), None, "there is nothing to lose");
        app.key(Key::Up);
        assert!(keeper.close(&app).unwrap_err().starts_with("Not saved"));
        assert!(keeper.save(&app).starts_with("Not saved"));

        fs::remove_file(dir.join("block")).unwrap();
        tick(&mut keeper, &app, seconds(20));
        tick(&mut keeper, &app, seconds(23));
        assert_eq!(keeper.warning(), None, "it is tried again");
        assert!(dir.join("block/s.toml").exists());
    }
}
