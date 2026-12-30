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
fn only_a_named_session_has_to_exist() {
    let dir = folder("missing");
    let out = run(&dir, &["--session", "typo.toml", "--syx-write", "1", "a.syx"]);
    assert!(!out.status.success() && !dir.join("a.syx").exists());
    let out = run(&dir, &["--session", "typo.toml", "--render", "a.wav", "--bars", "1"]);
    assert!(!out.status.success() && !dir.join("a.wav").exists());
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("typo.toml: "));
    // Without a name it is the start song until there is a session
    assert!(run(&dir, &["--render", "a.wav", "--bars", "1"]).status.success());
    assert!(dir.join("a.wav").exists());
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

#[test]
fn a_broken_theme_is_reported_and_skipped() {
    let dir = folder("theme");
    let themes = dir.join(".config/grooveterm/themes");
    fs::create_dir_all(&themes).unwrap();
    fs::write(themes.join("mine.toml"), "name = \n").unwrap();
    let out = run(&dir, &["--render", "a.wav", "--bars", "1"]);
    assert!(out.status.success());
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("mine.toml") && error.contains("line 1"), "{error}");
}
