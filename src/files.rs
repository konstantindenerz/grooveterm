//! Session and theme files.

use rack::App;
use std::fs::File;
use std::io::{Error, ErrorKind, Result, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, fs};

pub fn config_dir() -> Option<PathBuf> {
    let config = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let base = config.or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".config")))?;
    Some(base.join("grooveterm"))
}

pub fn at(path: &Path, e: impl std::fmt::Display) -> Error {
    Error::other(format!("{}: {e}", path.display()))
}

pub fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| at(path, e))
}

/// Returns what the file holds, and a line about the keys in it that are not known. A missing file
/// is not an error, it is written with the first change.
pub fn load_session(app: &mut App, path: &Path) -> Result<(Option<String>, Option<String>)> {
    match fs::read_to_string(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok((None, None)),
        Err(e) => Err(at(path, e)),
        Ok(text) => {
            let ignored = app.restore(&text).map_err(|e| at(path, e))?;
            let name = path.file_name().unwrap_or_default().display().to_string();
            Ok((Some(text), rack::ignored_notice(&name, &ignored)))
        }
    }
}

/// Copies a file next to itself. `None` if there is nothing to copy.
pub fn back_up(path: &Path) -> Result<Option<PathBuf>> {
    let time = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs());
    let copy = path.with_extension(format!("{time}.toml"));
    match fs::copy(path, &copy) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(at(path, e)),
        Ok(_) => Ok(Some(copy)),
    }
}

/// Why a session was not written.
#[derive(Clone, PartialEq, Debug)]
pub enum Trouble {
    /// The file no longer holds what this program read or wrote last
    Changed,
    Failed(String),
}

impl From<Error> for Trouble {
    fn from(e: Error) -> Self {
        // The number at the end of system errors helps nobody
        let text = e.to_string();
        Trouble::Failed(text.split(" (os error").next().unwrap_or_default().into())
    }
}

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Trouble::Changed => write!(f, "changed by someone else"),
            Trouble::Failed(why) => write!(f, "{why}"),
        }
    }
}

/// The file behind links, which may not exist yet.
fn target(path: &Path) -> PathBuf {
    let mut path = path.to_path_buf();
    // Enough for any sane chain of links, and an end for a circle
    for _ in 0..32 {
        match fs::read_link(&path) {
            Ok(link) => path = path.parent().unwrap_or(Path::new("")).join(link),
            Err(_) => break,
        }
    }
    path
}

/// Replaces the file in one step, so a crash while writing does not cost the old session.
/// `known` is what it should hold until now.
pub fn save_session(path: &Path, text: &str, known: Option<&str>) -> std::result::Result<(), Trouble> {
    let path = target(path);
    match fs::read(&path) {
        Ok(now) if now == text.as_bytes() => return Ok(()),
        Ok(now) if known.is_none_or(|known| now != known.as_bytes()) => return Err(Trouble::Changed),
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
        _ => {}
    }
    let (draft, mut file) = draft(&path)?;
    let written = file.write_all(text.as_bytes()).and_then(|()| file.sync_all());
    written.and_then(|()| fs::rename(&draft, &path)).map_err(|e| {
        let _ = fs::remove_file(&draft);
        e.into()
    })
}

/// Tells if saving would work, without touching the session.
pub fn check_session(path: &Path) -> Result<()> {
    let (draft, _) = draft(&target(path))?;
    fs::remove_file(draft)
}

/// An empty file next to the session with the same permissions.
fn draft(path: &Path) -> Result<(PathBuf, File)> {
    let permissions = fs::metadata(path).ok().map(|m| m.permissions());
    // Renaming would replace a protected file without asking
    if permissions.as_ref().is_some_and(|p| p.readonly()) {
        return Err(Error::new(ErrorKind::PermissionDenied, "the file is read-only"));
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    // Another instance may be saving at the same moment
    let draft = path.with_extension(format!("{}.tmp", std::process::id()));
    let file = File::create(&draft)?;
    if let Some(permissions) = permissions {
        fs::set_permissions(&draft, permissions)?;
    }
    Ok((draft, file))
}

/// Writes a session that cannot go where it belongs into the first folder that takes it.
pub fn rescue_session(path: Option<&Path>, text: &str) -> Option<PathBuf> {
    let time = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs());
    let beside = path.and_then(|p| Some(target(p).parent()?.to_path_buf()));
    let home = env::var_os("HOME").map(PathBuf::from);
    let folders = [beside, config_dir(), home, Some(env::temp_dir())];
    folders.into_iter().flatten().find_map(|dir| {
        fs::create_dir_all(&dir).ok()?;
        let copy = dir.join(format!("session.unsaved-{time}.toml"));
        let mut file = File::create_new(&copy).ok()?;
        file.write_all(text.as_bytes()).and_then(|()| file.sync_all()).ok()?;
        Some(copy)
    })
}

/// Adds every `*.toml` of the folder, in the order of their names. Broken ones are left out,
/// returned are a line for the screen and the whole reason.
pub fn load_themes(app: &mut App, dir: &Path) -> Vec<(String, String)> {
    let Ok(entries) = fs::read_dir(dir) else { return vec![] };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.retain(|p| p.extension().is_some_and(|e| e == "toml"));
    paths.sort();
    let mut problems = vec![];
    for path in paths {
        let added = match fs::read_to_string(&path) {
            Ok(text) => app.add_theme(&text).map_err(|e| (e.message().to_string(), at(&path, e))),
            Err(e) => Err((e.to_string(), at(&path, e))),
        };
        if let Err((short, long)) = added {
            let name = path.file_name().unwrap_or_default().display();
            problems.push((format!("Theme {name} skipped: {short}"), long.to_string()));
        }
    }
    problems
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use rack::Song;

    /// An empty folder of its own for each test.
    pub fn folder(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("grooveterm-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn saving_keeps_foreign_changes() {
        let path = folder("foreign").join("new/s.toml");
        save_session(&path, "a", None).unwrap();
        save_session(&path, "b", Some("a")).unwrap();
        fs::write(&path, "theirs").unwrap();
        assert_eq!(save_session(&path, "c", Some("b")), Err(Trouble::Changed));
        assert_eq!(save_session(&path, "c", None), Err(Trouble::Changed));
        assert_eq!(fs::read_to_string(&path).unwrap(), "theirs");
        fs::remove_file(&path).unwrap();
        save_session(&path, "c", Some("b")).unwrap();
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1, "no drafts stay behind");
    }

    #[cfg(unix)]
    #[test]
    fn saving_writes_through_links() {
        let dir = folder("links");
        fs::create_dir(dir.join("dotfiles")).unwrap();
        std::os::unix::fs::symlink("dotfiles/real.toml", dir.join("link.toml")).unwrap();
        std::os::unix::fs::symlink("link.toml", dir.join("s.toml")).unwrap();
        // The first time the target does not exist yet
        for (text, known) in [("a", None), ("b", Some("a"))] {
            save_session(&dir.join("s.toml"), text, known).unwrap();
            assert_eq!(fs::read_to_string(dir.join("dotfiles/real.toml")).unwrap(), text);
            assert!(dir.join("s.toml").is_symlink() && dir.join("link.toml").is_symlink());
        }
    }

    #[cfg(unix)]
    #[test]
    fn saving_keeps_the_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let path = folder("permissions").join("s.toml");
        fs::write(&path, "a").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        save_session(&path, "b", Some("a")).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
        assert!(check_session(&path).is_err());
        assert!(save_session(&path, "c", Some("b")).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "b");
    }

    #[test]
    fn a_broken_theme_does_not_keep_the_others_out() {
        let dir = folder("themes");
        let silver = include_str!("../crates/rack/themes/silver.toml");
        fs::write(dir.join("a.toml"), "name = \"half\"\n").unwrap();
        fs::write(dir.join("b.toml"), silver.replace("silver", "mint")).unwrap();
        fs::write(dir.join("c.toml"), [0xff, 0xfe]).unwrap();
        let mut app = App::new(Song::default(), 1);
        let problems = load_themes(&mut app, &dir);
        assert_eq!(problems.len(), 2);
        assert!(problems[0].0.starts_with("Theme a.toml skipped: missing field"), "{}", problems[0].0);
        assert_eq!(app.skin.cases().last(), Some(&"mint"));
    }
}
