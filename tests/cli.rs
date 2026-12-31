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

#[test]
fn a_render_says_what_it_wrote() {
    let dir = folder("render");
    let out = run(&dir, &["--render", "a.wav", "--bars", "8"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "Wrote 8 bars, 15.0 s, to a.wav.\n");
    assert_eq!(fs::metadata(dir.join("a.wav")).unwrap().len(), 44 + 720000 * 2);

    let out = run(&dir, &["--render", "b.wav", "--bars", "1", "--bits", "24", "--stems"]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert_eq!(said, "Wrote 1 bar, 1.9 s, to b.wav, b-bass.wav and b-drums.wav.\n");
    let files = ["b.wav", "b-bass.wav", "b-drums.wav"].map(|name| fs::read(dir.join(name)).unwrap());
    for file in &files {
        assert_eq!((file.len(), file[34]), (44 + 90000 * 3, 24));
    }
    assert!(files[0] != files[1] && files[0] != files[2] && files[1] != files[2]);
}

#[test]
fn wrong_values_for_a_render_are_refused() {
    let dir = folder("values");
    for wrong in [["--bars", "0"], ["--bars", "x"], ["--bars", "1000"], ["--bits", "8"], ["--bits", "x"]] {
        let out = run(&dir, &[&["--render", "a.wav"], &wrong[..]].concat());
        assert_eq!(out.status.code(), Some(2), "{wrong:?}");
        assert!(String::from_utf8_lossy(&out.stderr).starts_with(wrong[0]), "{wrong:?}");
        assert!(!dir.join("a.wav").exists(), "{wrong:?}");
    }
}

#[test]
fn the_help_names_the_drum_notes() {
    let out = run(&folder("help"), &["--help"]);
    assert!(out.status.success());
    let help = String::from_utf8_lossy(&out.stdout).replace('\n', " ");
    let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
    let notes =
        "36 bass drum, 40 snare, 45 low tom, 50 high tom, 51 cymbal, 39 clap, 46 open hat, 42 closed hat";
    assert!(help.contains(notes), "{help}");
}

#[test]
fn wrong_values_for_the_sound_device_are_refused() {
    let dir = folder("sound");
    for wrong in ["0", "15", "8193", "x"] {
        let out = run(&dir, &["--buffer", wrong]);
        assert_eq!(out.status.code(), Some(2), "{wrong}");
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("--buffer needs a number"), "{wrong}");
    }
    // The value is fine and not needed for a file
    assert!(run(&dir, &["--buffer", "256", "--render", "a.wav", "--bars", "1"]).status.success());
    let out = run(&dir, &["--audio-device", "no device has this name"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(!out.stderr.is_empty());
}

#[test]
fn sound_devices_are_listed_after_the_midi_ports() {
    let out = run(&folder("list"), &["--midi-list"]);
    // Machines without MIDI or sound say so and list nothing
    if out.status.success() {
        let said = String::from_utf8_lossy(&out.stdout);
        let places =
            ["Inputs, for --midi-in", "Outputs, for --midi-out", "Sound devices, for --audio-device"]
                .map(|title| said.find(title).unwrap());
        assert!(places.is_sorted(), "{said}");
    }
}
