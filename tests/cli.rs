//! Runs the program without its screen.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};

fn folder(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("grooveterm-cli-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(home: &Path, args: &[&str]) -> Output {
    let mut program = Command::new(env!("CARGO_BIN_EXE_grooveterm"));
    program.current_dir(home).env("HOME", home).env_remove("XDG_CONFIG_HOME").args(args).output().unwrap()
}

#[test]
fn a_mistake_in_the_session_stops_and_leaves_the_file() {
    let dir = folder("mistake");
    let text = "[bassline]\npatterns = [\n  \"0 H 3\",\n]\n";
    fs::write(dir.join("s.toml"), text).unwrap();
    let out = run(&dir, &["--session", "s.toml", "--render", "a.wav"]);
    assert!(!out.status.success());
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.starts_with("s.toml: line 3, pattern 1: \"H\" is no step"), "{error}");
    assert_eq!(fs::read_to_string(dir.join("s.toml")).unwrap(), text);
}
