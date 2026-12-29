//! Session and theme files.

use rack::App;
use std::io::{Error, ErrorKind, Result};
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

/// A missing file is not an error, it is written on quit.
pub fn load_session(app: &mut App, path: &Path) -> Result<()> {
    match fs::read_to_string(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(at(path, e)),
        Ok(text) => app.restore(&text).map_err(|e| at(path, e)),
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

pub fn save_session(app: &App, path: &Path) -> Result<()> {
    let save = || {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        // A crash while writing must not cost the old session
        let draft = path.with_extension("tmp");
        fs::write(&draft, app.session())?;
        fs::rename(draft, path)
    };
    save().map_err(|e| at(path, e))
}

/// Adds every `*.toml` of the folder, in the order of their names.
pub fn load_themes(app: &mut App, dir: &Path) -> Result<()> {
    let Ok(entries) = fs::read_dir(dir) else { return Ok(()) };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.retain(|p| p.extension().is_some_and(|e| e == "toml"));
    paths.sort();
    for path in paths {
        let text = fs::read_to_string(&path).map_err(|e| at(&path, e))?;
        app.add_theme(&text).map_err(|e| at(&path, e))?;
    }
    Ok(())
}
