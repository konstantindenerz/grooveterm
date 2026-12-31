use super::*;
use crate::ui;
use panelkit::Look;
use ratatui_core::{buffer::Buffer, layout::Rect};

fn app() -> App {
    App::new(Song::default(), 7)
}

fn press(app: &mut App, keys: &str) {
    for c in keys.chars() {
        app.key(match c {
            '\n' => Key::Enter,
            '\x1b' => Key::Esc,
            '\x08' => Key::Backspace,
            c => Key::Char(c),
        });
    }
}

fn draw(app: &mut App, width: u16, height: u16) -> Buffer {
    let mut buf = Buffer::empty(Rect::new(0, 0, width, height));
    ui::draw(app, &mut buf);
    buf
}

fn text(buf: &Buffer) -> String {
    buf.content.iter().map(|c| c.symbol()).collect()
}

const SIZES: [(u16, u16); 7] = [(80, 24), (111, 60), (112, 34), (136, 34), (186, 50), (240, 40), (300, 90)];

#[test]
fn every_control_can_be_jumped_to() {
    for machine in Machine::ALL {
        for (control, letter) in all_controls(machine).zip(keymap::JUMP.chars()) {
            let mut app = app();
            app.run(Command::Front(machine));
            press(&mut app, &format!("f{letter}"));
            assert_eq!(app.selected_control(), Some(control), "{}", CONTROLS[control].name);
        }
        assert!(all_controls(machine).count() <= keymap::JUMP.len());
    }
}

#[test]
fn q_only_quits_where_it_means_nothing_else() {
    let mut app = app();
    assert!(app.quits(Key::Char('q')));
    for before in ["f", "T"] {
        press(&mut app, before);
        assert!(!app.quits(Key::Char('q')), "after {before}");
        press(&mut app, "q");
    }
    assert!(!app.quit);
}

#[test]
fn every_control_belongs_to_a_machine() {
    let mut seen: Vec<_> = Machine::ALL.into_iter().flat_map(all_controls).collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), CONTROLS.len());
    for m in Machine::ALL {
        for s in Section::ALL {
            assert!(controls_of(m, s).iter().all(|i| CONTROLS[*i].section == s));
        }
    }
}

#[test]
fn arrows_reach_every_control_of_a_section() {
    for machine in Machine::ALL {
        for section in Section::ALL {
            let controls = controls_of(machine, section);
            let Some(first) = controls.first() else { continue };
            let mut app = app();
            app.run(Command::Front(machine));
            app.select(*first);
            for i in controls {
                assert_eq!(app.selected_control(), Some(*i));
                press(&mut app, "l");
            }
        }
    }
}

#[test]
fn undo_covers_notes_hits_and_knobs() {
    let mut app = app();
    let start = app.song;
    press(&mut app, "2K7klakso0jj\na1Kr8lllr");
    assert_ne!(app.song, start);
    press(&mut app, &"z".repeat(30));
    assert_eq!(app.song, start);
    press(&mut app, &"Z".repeat(30));
    assert_ne!(app.song, start);
}

#[test]
fn write_mode_plays_the_letters_as_keys() {
    let mut app = app();
    press(&mut app, "iawz.\x1b");
    let line = app.song.bass[0];
    assert_eq!(line[..3].iter().map(|s| s.note).collect::<Vec<_>>(), [0, 1, 8]);
    assert_eq!(line[3].gate, Gate::Rest);
    assert_eq!(app.decks[0].step, 4);
    assert_eq!(app.mode, Mode::Normal);
}

#[test]
fn escape_brings_the_old_theme_back() {
    let mut app = app();
    let before = app.skin.choice.clone();
    press(&mut app, "Tjlb");
    assert_ne!(app.skin.choice, before);
    press(&mut app, "\x1b");
    assert_eq!(app.skin.choice, before);
    press(&mut app, "Tjl\n");
    assert_ne!(app.skin.choice, before);
    assert_eq!(app.mode, Mode::Normal);
}

#[test]
fn a_popup_covers_the_panel() {
    let mut app = app();
    press(&mut app, "T");
    draw(&mut app, 186, 50);
    let reaches_panel = |c: &Command| matches!(c, Command::Grab(_) | Command::PlayNote(_) | Command::Swap);
    assert!(!app.hits.iter().any(|(_, c)| reaches_panel(c)));
}

#[test]
fn no_key_panics_anywhere() {
    let keys = "()%*&CFRhjklHLJK\n\x08aosxtrnypmecbvTDAMZz+-?.iq\x1b ";
    for machine in Machine::ALL {
        for section in Section::ALL {
            for (i, a) in keys.char_indices() {
                let mut app = app();
                app.run(Command::Front(machine));
                app.focus(section);
                press(&mut app, &format!("{a}{}", &keys[i..]));
                draw(&mut app, 112, 34);
            }
        }
    }
}

#[test]
fn every_size_shows_the_whole_machine() {
    for (width, height) in SIZES {
        for machine in Machine::ALL {
            let mut app = app();
            app.run(Command::Front(machine));
            draw(&mut app, width, height);
            let shown = |command| app.hits.iter().any(|(_, c)| *c == command);
            for i in all_controls(machine) {
                let k = &CONTROLS[i];
                let next = Command::Set(i, (app.song.knobs[i] + 1) % (k.max + 1));
                assert!(shown(Command::Grab(i)) || shown(next), "{} at {width}x{height}", k.name);
            }
            for s in Section::ALL {
                assert!(shown(Command::Section(s as usize)), "{s:?} at {width}x{height}");
            }
            assert!(shown(Command::LoadSlot(7)) && shown(Command::PickLink(7)) && shown(Command::RunStop));
            for (area, command) in app.hits.iter() {
                let inside = area.right() <= width && area.bottom() <= height;
                assert!(inside, "{command:?} at {area:?} on {width}x{height}");
            }
        }
    }
}

#[test]
fn the_panel_fills_the_screen() {
    for (width, height) in SIZES {
        let mut app = app();
        app.skin.pick_case_named("silver");
        app.skin.choice.look = Look::Blocks;
        let buf = draw(&mut app, width, height);
        for y in 0..height - 2 {
            for x in [0, width - 1] {
                assert_ne!(
                    panelkit::Rgb::from(buf[(x, y)].bg),
                    panelkit::BLACK,
                    "{x}, {y} of {width}x{height} {:?}",
                    buf[(x, y)]
                );
            }
        }
    }
}

#[test]
fn draws_in_every_look_and_case() {
    for look in Look::ALL {
        for case in 0..4 {
            for keys in ["", "f", "?", "T", "0", "0f", " "] {
                let mut app = app();
                app.skin.choice.look = look;
                app.skin.pick_case(case);
                press(&mut app, keys);
                for (width, height) in SIZES {
                    draw(&mut app, width, height);
                }
            }
        }
    }
}

#[test]
fn small_terminals_get_a_hint() {
    assert!(text(&draw(&mut app(), 60, 20)).contains("needs 80x24"));
    draw(&mut app(), 1, 1);
}

#[test]
fn a_click_sets_the_step_under_the_mouse() {
    let mut app = app();
    app.run(Command::Swap);
    draw(&mut app, 136, 34);
    let target = Command::HitAt(2, 5);
    let (area, _) = *app.hits.iter().find(|(_, c)| *c == target).unwrap();
    app.pointer(Pointer::Down, area.x + 1, area.y);
    assert_eq!(app.song.drums[0][2], 1 << 5);
}

#[test]
fn dragging_a_knob_is_one_change() {
    let mut app = app();
    draw(&mut app, 136, 34);
    let (area, _) = *app.hits.iter().find(|(_, c)| *c == Command::Grab(CUTOFF)).unwrap();
    let start = app.song.knobs[CUTOFF];
    app.pointer(Pointer::Down, area.x, area.y + 3);
    app.pointer(Pointer::Drag, area.x, area.y + 2);
    app.pointer(Pointer::Drag, area.x, area.y + 1);
    app.pointer(Pointer::Up, area.x, area.y + 1);
    assert_eq!(app.song.knobs[CUTOFF], start + 12);
    press(&mut app, "z");
    assert_eq!(app.song.knobs[CUTOFF], start);
}

fn click(app: &mut App, kind: Pointer, target: Command) {
    let (area, _) = *app.hits.iter().find(|(_, c)| *c == target).unwrap();
    app.pointer(kind, area.x, area.y);
}

/// Takes every message and stays on the first step.
struct Silent {
    queued: [Option<usize>; 2],
}

impl Sound for Silent {
    fn send(&mut self, msg: crate::engine::Msg) -> bool {
        if let crate::engine::Msg::Queue(machine, pattern) = msg {
            self.queued[machine as usize] = pattern;
        }
        true
    }

    fn position(&self) -> Option<Position> {
        Some(Position { step: [0; 2], half_beat: 0, pattern: [0; 2], queued: self.queued, chain_pos: [0; 2] })
    }

    fn read(&mut self, _: &mut Vec<f32>) {}
}

#[test]
fn drums_can_be_muted_from_anywhere() {
    for keys in ["", "0", "2", "i", "0i", "8"] {
        let mut app = app();
        press(&mut app, keys);
        let (machine, mode) = (app.machine, app.mode.clone());
        app.key(Key::F(1));
        press(&mut app, ",k");
        assert!(app.song.voice_muted[1] && app.song.voice_muted[8], "after {keys:?}");
        assert_eq!(app.song.voice_muted.iter().filter(|m| **m).count(), 2);
        assert_eq!((app.machine, &app.mode), (machine, &mode));
        press(&mut app, ",\x1b,q");
        assert_eq!((app.mode, app.quit), (mode, false));
        assert_eq!(app.song.bass, Song::default().bass);
        assert_eq!(app.song.drums, Song::default().drums);
    }
}

#[test]
fn the_pinned_knob_turns_whatever_is_in_front() {
    let mut app = app();
    let start = app.song.knobs;
    press(&mut app, "k[k[");
    assert_eq!(app.song.knobs[CUTOFF], start[CUTOFF] + 2);
    assert_eq!(app.song.knobs[RESO], start[RESO] - 2);
    press(&mut app, "0{");
    assert_eq!(app.song.knobs[RESO], start[RESO] - 12);
    assert_eq!((app.machine, app.section()), (Machine::Drums, Section::Steps));
    press(&mut app, "iö\x1b");
    assert_eq!(app.song.knobs[RESO], start[RESO] - 13);
    // Both hands at once do not flood the undo history
    press(&mut app, "zz");
    assert_eq!(app.song.knobs, start);
}

#[test]
fn pinning_follows_the_selection_and_the_right_button() {
    let mut app = app();
    press(&mut app, "P");
    assert_eq!(app.pinned, Some(CUTOFF));
    press(&mut app, "P[");
    assert_eq!(app.pinned, None);
    assert_eq!(app.song, Song::default());
    press(&mut app, "7P");
    assert_eq!(app.pinned, None);
    draw(&mut app, 112, 34);
    click(&mut app, Pointer::Pin, Command::Grab(DRIVE));
    assert_eq!((app.pinned, app.selected_control()), (Some(DRIVE), Some(DRIVE)));
    click(&mut app, Pointer::Pin, Command::Set(WAVEFORM, 1));
    assert_eq!((app.pinned, app.song.knobs[WAVEFORM]), (Some(WAVEFORM), 0));
}

#[test]
fn the_other_machine_changes_its_pattern_in_the_background() {
    let mut app = app();
    press(&mut app, "<");
    assert_eq!((app.decks[0].pattern, app.decks[1].pattern), (0, PATTERNS - 1));
    press(&mut app, ">");
    app.connect(Box::new(Silent { queued: [None; 2] }));
    press(&mut app, " >>");
    app.sync(std::time::Duration::ZERO);
    assert_eq!((app.decks[1].pattern, app.decks[1].queued), (0, Some(2)));
    assert_eq!(app.decks[0].queued, None);
    for (width, height) in SIZES {
        assert!(text(&draw(&mut app, width, height)).contains("›3"), "{width}x{height}");
    }
    press(&mut app, "<<");
    app.sync(std::time::Duration::ZERO);
    assert_eq!(app.decks[1].queued, None);
    assert_eq!(app.machine, Machine::Bass);
}

#[test]
fn the_mouse_plays_the_machine_in_the_background() {
    for (width, height) in SIZES {
        let mut app = app();
        draw(&mut app, width, height);
        click(&mut app, Pointer::Down, Command::Mute(2));
        click(&mut app, Pointer::Down, Command::QueueOther(1));
        assert!(app.song.voice_muted[2], "{width}x{height}");
        assert_eq!((app.machine, app.decks[1].pattern), (Machine::Bass, 1));
        click(&mut app, Pointer::Down, Command::Swap);
        assert_eq!(app.machine, Machine::Drums);
    }
}

#[test]
fn the_pinned_value_is_always_on_screen() {
    for (width, height) in SIZES {
        for keys in ["", "0", "7", "i"] {
            let mut app = app();
            press(&mut app, keys);
            assert!(text(&draw(&mut app, width, height)).contains("[ ] RESO 96"), "{width}x{height}");
        }
    }
}

/// Reports whatever the test puts in.
struct FakeSound(std::rc::Rc<std::cell::Cell<[usize; 2]>>);

impl Sound for FakeSound {
    fn send(&mut self, _: crate::engine::Msg) -> bool {
        true
    }

    fn position(&self) -> Option<Position> {
        let step = self.0.get();
        Some(Position { step, half_beat: 0, pattern: [0; 2], queued: [None; 2], chain_pos: [0; 2] })
    }

    fn read(&mut self, _: &mut Vec<f32>) {}
}

#[test]
fn a_running_sweep_is_recorded_step_by_step() {
    let at = std::rc::Rc::new(std::cell::Cell::new([0, 0]));
    let mut app = app();
    app.connect(Box::new(FakeSound(at.clone())));
    let start = app.song;
    press(&mut app, "i ");
    for step in 0..3 {
        at.set([step, 9]);
        app.sync(std::time::Duration::from_millis(step as u64 * 100));
        app.key(Key::ShiftUp);
    }
    let cutoff = |app: &App, step: usize| app.locks(step).get(CUTOFF);
    let base = start.knobs[CUTOFF];
    assert_eq!(
        [0, 1, 2, 3].map(|s| cutoff(&app, s)),
        [Some(base + 10), Some((base + 20).min(99)), Some((base + 30).min(99)), None]
    );
    assert_eq!(app.song.knobs, start.knobs);
    press(&mut app, "\x1bz");
    assert_eq!(app.song, start);
}

#[test]
fn stopped_write_mode_locks_the_step_under_the_cursor() {
    let mut app = app();
    press(&mut app, "is");
    app.key(Key::Tab);
    app.key(Key::Down);
    let reso = app.song.knobs[RESO];
    assert_eq!(app.locks(1).get(RESO), Some(reso - 1));
    assert_eq!(app.knob(RESO), reso - 1);
    press(&mut app, "\x1b*");
    assert!(app.locks(1).is_empty());
    press(&mut app, "z&");
    assert!(app.locks(1).is_empty());
}

#[test]
fn length_and_scale_belong_to_the_pattern() {
    let mut app = app();
    press(&mut app, "7((((%");
    assert_eq!(app.song.timing[0][0], Timing { steps: 12, triplets: true });
    assert_eq!(app.song.timing[1][0], Timing::default());
    app.key(Key::Left);
    assert_eq!(app.deck().step, 11);
    app.key(Key::Right);
    assert_eq!(app.deck().step, 0);
    press(&mut app, "8yllp");
    assert_eq!(app.song.timing[0][2], app.song.timing[0][0]);
    press(&mut app, &"z".repeat(9));
    assert_eq!(app.song, Song::default());
}

#[test]
fn short_patterns_draw_in_every_size() {
    let mut app = app();
    app.song.timing = [[Timing { steps: 1, triplets: true }; PATTERNS]; 2];
    app.song.locks[0][0].set(CUTOFF, 3);
    app.song.locks[0][15].set(CUTOFF, 3);
    for (width, height) in SIZES {
        for _ in Machine::ALL {
            app.run(Command::Swap);
            assert!(text(&draw(&mut app, width, height)).contains("LAST 1 "));
        }
    }
}

/// Plays along in the tests, one block behind like a sound card.
struct Late(std::rc::Rc<std::cell::RefCell<Position>>);

impl Sound for Late {
    fn send(&mut self, _: crate::engine::Msg) -> bool {
        true
    }

    fn position(&self) -> Option<Position> {
        Some(self.0.borrow().clone())
    }

    fn read(&mut self, _: &mut Vec<f32>) {}
}

fn late(app: &mut App) -> std::rc::Rc<std::cell::RefCell<Position>> {
    let start =
        Position { step: [0; 2], half_beat: 0, pattern: [0; 2], queued: [None; 2], chain_pos: [0; 2] };
    let at = std::rc::Rc::new(std::cell::RefCell::new(start));
    app.connect(Box::new(Late(at.clone())));
    at
}

#[test]
fn two_quick_presses_count_before_the_engine_answers() {
    let mut app = app();
    let at = late(&mut app);
    press(&mut app, " ");
    for key in ">>".chars() {
        app.sync(std::time::Duration::ZERO);
        app.key(Key::Char(key));
    }
    app.sync(std::time::Duration::ZERO);
    assert_eq!(app.decks[1].queued, Some(2));
    at.borrow_mut().queued[1] = Some(2);
    app.sync(std::time::Duration::ZERO);
    at.borrow_mut().queued[1] = None;
    at.borrow_mut().pattern[1] = 2;
    app.sync(std::time::Duration::ZERO);
    assert_eq!((app.decks[1].pattern, app.decks[1].queued), (2, None));
}

#[test]
fn the_news_of_a_waiting_pattern_ends_when_it_plays() {
    let mut app = app();
    let at = late(&mut app);
    press(&mut app, " 8ll\n");
    let news = "Bassline: pattern 3 when this one ends.";
    assert_eq!(app.message, news);
    at.borrow_mut().queued[0] = Some(2);
    app.sync(std::time::Duration::ZERO);
    assert!(text(&draw(&mut app, 80, 24)).contains(news));
    at.borrow_mut().queued[0] = None;
    at.borrow_mut().pattern[0] = 2;
    app.sync(std::time::Duration::ZERO);
    assert!(!text(&draw(&mut app, 80, 24)).contains("when this one ends"));
    assert_eq!(app.notice(), "");

    // What was said since then stays
    press(&mut app, "l\n");
    app.message = "Saved.".into();
    at.borrow_mut().pattern[0] = 3;
    app.sync(std::time::Duration::ZERO);
    assert_eq!(app.notice(), "Saved.");
    // And so does the news of a pattern that still waits
    press(&mut app, ">");
    at.borrow_mut().queued[1] = Some(1);
    app.sync(std::time::Duration::ZERO);
    assert_eq!(app.notice(), "Drums: pattern 2 when this one ends.");
}

#[test]
fn undo_and_redo_say_what_came_back() {
    let cases = [
        ("1K", "CUTOFF back to 42", "CUTOFF back to 52"),
        ("3l\n", "WAVEFORM back to SAW", "WAVEFORM back to SQUARE"),
        ("7k", "bassline pattern 1", "bassline pattern 1"),
        ("7(", "bassline pattern 1", "bassline pattern 1"),
        ("8llr", "bassline pattern 3", "bassline pattern 3"),
        ("07\n", "drums pattern 1", "drums pattern 1"),
        ("08lC", "drums pattern 2", "drums pattern 2"),
        ("9k", "bassline track", "bassline track"),
        ("09n", "drums track", "drums track"),
    ];
    for (keys, undone, redone) in cases {
        let mut app = app();
        press(&mut app, keys);
        press(&mut app, "z");
        assert_eq!(app.message, format!("Undone: {undone}."), "after {keys}");
        press(&mut app, "Z");
        assert_eq!(app.message, format!("Redone: {redone}."), "after {keys}");
        press(&mut app, "Z");
        assert_eq!(app.message, "Nothing to redo.");
    }
}

#[test]
fn undo_says_no_more_than_fits_the_small_screen() {
    let mut app = app();
    let before = app.song;
    app.save();
    app.song.knobs[TEMPO] += 1;
    app.song.bass[7] = parse_bass("1");
    app.song.drums[7][BD] = 1;
    app.song.chains[1] = Chain::new(&[7]);
    app.settle();
    press(&mut app, "z");
    assert_eq!((app.message.as_str(), app.song == before), ("Undone.", true));
    app.save();
    app.song.knobs[CUTOFF] += 1;
    app.song.knobs[RESO] -= 1;
    app.song.bass[7] = parse_bass("1");
    app.settle();
    press(&mut app, "z");
    assert_eq!(app.message, "Undone: CUTOFF and RESO, bassline pattern 8.");
    for keys in ["1K", "3l\n", "8llr", "09n"] {
        let mut app = self::app();
        press(&mut app, keys);
        press(&mut app, "z");
        assert!(text(&draw(&mut app, 80, 24)).contains(&app.message), "after {keys}");
    }
}

#[test]
fn a_tap_before_the_end_lands_in_the_next_pattern() {
    let mut app = app();
    app.song.drums = Default::default();
    let at = late(&mut app);
    press(&mut app, " 0>");
    app.run(Command::LoadSlot(4));
    at.borrow_mut().queued[1] = Some(4);
    at.borrow_mut().step[1] = 15;
    app.sync(std::time::Duration::ZERO);
    app.sync(std::time::Duration::from_millis(100));
    app.run(Command::Tap(1));
    assert_eq!((app.song.drums[0][1], app.song.drums[4][1]), (0, 1));
}

#[test]
fn undo_keeps_separate_changes_apart() {
    let mut app = app();
    app.run(Command::Set(CUTOFF, 80));
    app.run(Command::Reset);
    press(&mut app, "z");
    assert_eq!(app.song.knobs[CUTOFF], 80);
    // Nothing changes at the longest length, so redo is still there
    press(&mut app, "7)Z");
    app.run(Command::Redo);
    assert_eq!(app.song.knobs[CUTOFF], CONTROLS[CUTOFF].start);

    let mut app = self::app();
    press(&mut app, "i");
    for _ in 0..3 {
        app.key(Key::Up);
        app.key(Key::Right);
    }
    app.run(Command::Undo);
    assert_eq!([0, 1, 2].map(|s| app.locks(s).is_empty()), [false, false, true]);
}

#[test]
fn the_cursor_stays_inside_a_shorter_pattern() {
    let mut app = app();
    app.song.timing[1][1].steps = 4;
    press(&mut app, "0");
    app.run(Command::PickStep(12));
    app.run(Command::LoadSlot(1));
    assert_eq!(app.deck().step, 3);
}

#[test]
fn one_wrong_key_does_not_end_the_set() {
    let mut app = app();
    press(&mut app, " qzq");
    assert!(!app.quit);
    press(&mut app, "q");
    assert!(app.quit);
}

/// Plays along like [`Late`] and writes down the messages.
struct Log(std::rc::Rc<std::cell::RefCell<Position>>, std::rc::Rc<std::cell::RefCell<Vec<String>>>);

impl Sound for Log {
    fn send(&mut self, msg: crate::engine::Msg) -> bool {
        use crate::engine::Msg::*;
        let line = match msg {
            Audition { semitone, .. } => format!("play {semitone}"),
            Played(step) => format!("played {step}"),
            Realign => "realign".into(),
            Run(patterns) => format!("run {patterns:?}"),
            _ => return true,
        };
        self.1.borrow_mut().push(line);
        true
    }

    fn position(&self) -> Option<Position> {
        Some(self.0.borrow().clone())
    }

    fn read(&mut self, _: &mut Vec<f32>) {}
}

#[test]
fn new_notes_do_not_inherit_what_was_there() {
    let mut app = app();
    press(&mut app, &format!("i{}{}", ".".repeat(16), "a".repeat(16)));
    let plain = Step { gate: Gate::Note, ..Step::REST };
    assert_eq!(app.song.bass[0], [plain; STEPS]);
    // Straight over notes with accents and slides
    app.song.bass[0] = parse_bass("5^as 5^as 5^as 5^as");
    press(&mut app, "aaaa");
    assert_eq!(app.song.bass[0][..4], [plain; 4]);
    // A rest and a tie forget as well, on and off does not
    app.song.bass[0] = parse_bass("5^as 5^as 5^as");
    app.run(Command::PickStep(0));
    press(&mut app, "\x1bx\nlt\nl\n\n");
    assert_eq!(app.song.bass[0][..3], parse_bass("5 5 5^as")[..3]);
}

#[test]
fn random_rests_hide_nothing() {
    let mut app = app();
    for _ in 0..50 {
        press(&mut app, "7r");
        for step in app.song.bass[0].iter().filter(|s| !s.is_note()) {
            assert_eq!(*step, Step { gate: step.gate, ..Step::REST });
        }
    }
}

#[test]
fn accent_slide_and_octave_follow_the_note_just_written() {
    let mut app = app();
    press(&mut app, "iavsbdvbo.v");
    assert_eq!(app.song.bass[0][..4], parse_bass("0a 2s 4^as -")[..4]);
    assert_eq!(app.decks[0].step, 4);
    assert!(app.message.contains("No note on step 4"));
    // After a move they belong to the cursor again
    press(&mut app, "\x08\x08v");
    assert_eq!(app.song.bass[0][2], parse_bass("4^s")[0]);
}

#[test]
fn a_pattern_can_be_cleared_and_brought_back() {
    for keys in ["7", "8", "07", "08"] {
        let mut app = app();
        app.song.locks[0][3].set(CUTOFF, 3);
        app.song.timing = [[Timing { steps: 12, triplets: true }; PATTERNS]; 2];
        let before = app.song;
        press(&mut app, &format!("{keys}C"));
        if app.machine == Machine::Bass {
            assert_eq!(app.song.bass[0], [Step::REST; STEPS]);
            assert!(app.locks(3).is_empty());
        } else {
            assert_eq!(app.song.drums[0], DrumPattern::default());
        }
        assert_eq!(app.song.timing, before.timing);
        press(&mut app, "z");
        assert_eq!(app.song, before, "after {keys}");
    }
}

#[test]
fn the_pitch_walks_through_the_octaves() {
    let mut app = app();
    app.song.bass[0] = parse_bass("11 0 12 12_ 0_ 12^");
    let step = |app: &App, i: usize| format_bass(&app.song.bass[0]).split(' ').nth(i).unwrap().to_string();
    press(&mut app, "7k");
    assert_eq!(step(&app, 0), "0^");
    press(&mut app, "j");
    assert_eq!(step(&app, 0), "11");
    press(&mut app, "lj");
    assert_eq!(step(&app, 1), "11_");
    // The high C of a lower octave moves on from where it sounds
    press(&mut app, "lk");
    assert_eq!(step(&app, 2), "1^");
    press(&mut app, "jj");
    assert_eq!(step(&app, 2), "11");
    press(&mut app, "lk");
    assert_eq!(step(&app, 3), "1");

    // Both ends stop, and leave nothing to undo
    let before = app.song;
    press(&mut app, "ljjlkk");
    assert_eq!(app.song, before);
    press(&mut app, "hz");
    assert_ne!(app.song, before);

    // Every semitone on the way up, the high C key only at the very top
    app.song.bass[0] = parse_bass("0_");
    press(&mut app, "hhhh");
    for semitone in -11..=24 {
        press(&mut app, "k");
        let step = app.song.bass[0][0];
        assert_eq!(step.semitone(), semitone);
        assert_eq!(step.note == 12, semitone == 24);
    }
    for semitone in (-12..24).rev() {
        press(&mut app, "j");
        assert_eq!(app.song.bass[0][0].semitone(), semitone);
    }
    assert_eq!(app.song.bass[0], parse_bass("0_"));
}

#[test]
fn a_high_c_in_any_octave_loads_and_shows_as_before() {
    let mut app = app();
    let line = "12 12_ 12^ 0^ 11_ - - - - - - - - - - -";
    app.restore(&format!("[bassline]\npatterns = [\"{line}\"]\n")).unwrap();
    assert_eq!(app.song.bass[0], parse_bass(line));
    assert_eq!(format_bass(&app.song.bass[0]), line);
    press(&mut app, "7");
    let shown = text(&draw(&mut app, 136, 34));
    for label in [" C'  ", " C'↓ ", " C'↑ ", " C↑  ", " B↓  "] {
        assert!(shown.contains(label), "{label}");
    }
    assert!(shown.contains("STEP 1  C, high"));
}

#[test]
fn v_and_b_mean_accent_and_slide_on_a_step_and_nothing_elsewhere() {
    let mut steps = app();
    steps.song.bass[0] = parse_bass("5");
    press(&mut steps, "7vb");
    assert_eq!(steps.song.bass[0][0], parse_bass("5as")[0]);
    press(&mut steps, "vb");
    assert_eq!(steps.song.bass[0][0], parse_bass("5")[0]);
    // Look and emblem are in the themes, only dark mode has a key of its own
    for keys in ["1", "3", "7", "8", "9", "07", "08"] {
        let mut app = app();
        let (before, song) = (app.skin.choice.clone(), app.song);
        press(&mut app, keys);
        press(&mut app, "vb");
        assert_eq!(app.skin.choice, before, "after {keys}");
        assert!(app.song == song || keys == "7", "after {keys}");
        press(&mut app, "D");
        assert_ne!(app.skin.choice, before, "after {keys}");
    }
    let mut app = app();
    let (look, emblem) = (app.skin.choice.look, app.skin.emblem());
    press(&mut app, "Tlb\n");
    assert!(app.skin.choice.look != look && app.skin.emblem() != emblem);
}

#[test]
fn x_takes_one_drum_step_and_c_the_whole_row() {
    let mut app = app();
    press(&mut app, "07");
    let row = app.song.drums[0][BD];
    assert_eq!(row & 1, 1);
    press(&mut app, "x");
    assert_eq!(app.song.drums[0][BD], row & !1);
    // Off stays off, and leaves nothing to undo
    press(&mut app, "x");
    assert_eq!(app.song.drums[0][BD], row & !1);
    press(&mut app, "zc");
    assert_eq!(app.song.drums[0][BD], 0);
    assert_eq!(app.message, "BASS DRUM cleared. z undoes it.");
    press(&mut app, "z");
    assert_eq!(app.song.drums[0][BD], row);
    press(&mut app, "kkc");
    assert_eq!(app.message, "CLOSED HAT cleared. z undoes it.");
}

#[test]
fn the_key_bars_stay_as_they_are() {
    let bars = [
        ("1", "←→ control  ↑↓ turn  Shift+↑↓ by 10  Backspace reset  "),
        (
            "7",
            "←→ step  ↑↓ pitch  Enter on/off  a accent  s slide  o octave  t tie  x rest  r random  \
             ( ) % last step, triplets  C clear pattern  * & clear locks, all locks  ",
        ),
        (
            "07",
            "←→ step  ↑↓ voice  Enter on/off  a accent  m mute  e every 4/2/1  c clear  r random  \
             ( ) % last step, triplets  C clear pattern  ",
        ),
        (
            "i",
            "Esc done  ? help  a-k play  v b o accent slide octave  . rest  Ctrl+Z undo  \
             ↑↓ lock knob to step  Tab next knob  * clear locks  Backspace back  ",
        ),
        ("T", "↑↓ case  ←→ look  b emblem  Enter keep  Esc undo  "),
    ];
    for (keys, bar) in bars {
        let mut app = app();
        press(&mut app, keys);
        assert!(text(&draw(&mut app, 300, 90)).contains(&format!("  {bar}")), "after {keys}");
    }
}

#[test]
fn write_mode_shows_the_way_out_and_the_help() {
    for keys in ["i", "0i"] {
        let mut app = app();
        press(&mut app, keys);
        let small = text(&draw(&mut app, 80, 24));
        assert!(small.contains("Esc done  ? help"), "{small}");
        let before = app.song;
        press(&mut app, "?");
        assert!(text(&draw(&mut app, 80, 24)).contains("HELP, LETTER KEYS"));
        press(&mut app, "a");
        assert_eq!((app.is_writing(), app.song == before), (true, true));
    }
}

#[test]
fn the_help_lists_every_key_in_every_size() {
    let mut contexts = 0;
    for (width, height) in SIZES {
        for keys in ["1", "3", "7", "8", "9", "07", "i", "0i"] {
            let mut app = app();
            press(&mut app, keys);
            let writing = app.is_writing();
            let here = if writing { app.context() } else { app.section_context() };
            press(&mut app, "?");
            let shown = text(&draw(&mut app, width, height));
            let panel = if writing { &[][..] } else { keymap::EVERYWHERE };
            let all = panel.iter().chain(keymap::bindings(here)).chain(keymap::LIVE);
            for b in all.filter(|b| !b.label.is_empty()) {
                let found = shown
                    .match_indices(b.label)
                    .any(|(at, _)| shown[at + b.label.len()..].trim_start().starts_with(b.does));
                assert!(found, "{} {} at {width}x{height} after {keys}", b.label, b.does);
            }
            contexts += 1;
        }
    }
    assert_eq!(contexts, SIZES.len() * 8);
}

/// The pages of the list of all keys, one text for each.
fn all_keys(app: &mut App, width: u16, height: u16) -> Vec<String> {
    press(app, "??");
    let first = text(&draw(app, width, height));
    let pages = match first.split_once("ALL KEYS 1/") {
        Some((_, rest)) => rest.split(' ').next().unwrap().parse().unwrap(),
        None => 1,
    };
    let mut shown = vec![first];
    for page in 2..=pages {
        app.key(Key::Down);
        shown.push(text(&draw(app, width, height)));
        assert!(shown.last().unwrap().contains(&format!("ALL KEYS {page}/{pages}")), "{width}x{height}");
    }
    shown
}

#[test]
fn a_second_question_mark_lists_the_keys_of_every_place() {
    for (width, height) in SIZES {
        let mut app = app();
        let shown = all_keys(&mut app, width, height);
        assert!(shown[0].contains("ALL KEYS"), "{width}x{height}");
        let mut listed = 0;
        for (title, table) in keymap::ALL {
            assert!(shown.iter().any(|page| page.contains(title)), "{title} at {width}x{height}");
            for (label, does) in table.iter().filter_map(|b| b.listed()) {
                let found = shown.iter().any(|page| {
                    let places = page.match_indices(label);
                    places.into_iter().any(|(at, _)| page[at + label.len()..].trim_start().starts_with(does))
                });
                assert!(found, "{label} {does} at {width}x{height}");
                listed += 1;
            }
        }
        assert!(listed > 90);
    }
}

#[test]
fn the_list_of_all_keys_names_the_keys_the_key_bar_leaves_out() {
    let mut app = app();
    let shown = all_keys(&mut app, 80, 24).join("");
    for entry in ["x      step off", "v b    accent, slide", "Ctrl+Z  undo, Ctrl+Y redo"] {
        assert!(shown.contains(entry), "{entry}");
    }
}

#[test]
fn the_help_says_how_to_get_to_all_keys_and_any_other_key_closes_both() {
    for keys in ["1", "07", "i", "0i"] {
        let mut app = app();
        press(&mut app, keys);
        let (mode, song) = (app.mode.clone(), app.song);
        press(&mut app, "?");
        assert!(text(&draw(&mut app, 80, 24)).contains("? all keys"), "after {keys}");
        press(&mut app, "?");
        assert!(text(&draw(&mut app, 80, 24)).contains("ALL KEYS 1/"), "after {keys}");
        // The arrows turn the pages, and so does another question mark
        app.key(Key::Down);
        assert!(text(&draw(&mut app, 80, 24)).contains("ALL KEYS 2/"), "after {keys}");
        app.key(Key::Up);
        app.key(Key::Up);
        assert!(text(&draw(&mut app, 80, 24)).contains("ALL KEYS 1/"), "after {keys}");
        press(&mut app, "?");
        assert!(text(&draw(&mut app, 80, 24)).contains("ALL KEYS 2/"), "after {keys}");
        press(&mut app, "a");
        assert_eq!((&app.mode, app.song == song), (&mode, true), "after {keys}");
        // On the first page the arrows close like any other key
        press(&mut app, "?");
        app.key(Key::Down);
        assert_eq!(app.mode, mode, "after {keys}");
    }
}

#[test]
fn a_click_on_the_last_line_of_the_help_opens_all_keys() {
    let mut app = app();
    press(&mut app, "?");
    draw(&mut app, 80, 24);
    click(&mut app, Pointer::Down, Command::OpenHelp);
    assert!(text(&draw(&mut app, 80, 24)).contains("ALL KEYS 1/"));
    click(&mut app, Pointer::Down, Command::OpenHelp);
    assert!(text(&draw(&mut app, 80, 24)).contains("ALL KEYS 2/"));
    // No key in this list can be pressed, they belong to other places
    assert!(!app.hits.iter().any(|(_, c)| matches!(c, Command::Press(_))));
    click(&mut app, Pointer::Down, Command::Close);
    assert_eq!(app.mode, Mode::Normal);
}

#[test]
fn another_pattern_can_be_edited_while_one_plays() {
    let mut app = app();
    let at = late(&mut app);
    let start = app.song;
    press(&mut app, " 8llle");
    app.sync(std::time::Duration::ZERO);
    assert_eq!((app.decks[0].pattern, app.sounding(Machine::Bass)), (3, 0));
    assert_eq!((app.decks[0].queued, app.playhead(Machine::Bass)), (None, None));
    press(&mut app, "ia");
    app.key(Key::Up);
    assert_eq!(app.song.bass[3][0], Step { gate: Gate::Note, ..Step::REST });
    assert_eq!(app.song.locks[3][1].get(CUTOFF), Some(start.knobs[CUTOFF] + 1));
    assert_eq!((app.song.bass[0], app.song.locks[0]), (start.bass[0], start.locks[0]));
    for (width, height) in SIZES {
        let shown = text(&draw(&mut app, width, height));
        assert!(shown.contains("SHOWS 4  PLAYS 1") && shown.contains("▸1"), "{width}x{height}");
    }
    // The view stays when the playing pattern changes, until it follows again
    at.borrow_mut().pattern[0] = 5;
    app.sync(std::time::Duration::ZERO);
    assert_eq!((app.decks[0].pattern, app.sounding(Machine::Bass)), (3, 5));
    press(&mut app, "F");
    assert_eq!((app.decks[0].pattern, app.playhead(Machine::Bass)), (5, Some(0)));
    assert!(!text(&draw(&mut app, 80, 24)).contains("SHOWS"));
}

#[test]
fn holding_one_machine_leaves_the_other_alone() {
    let mut app = app();
    let at = late(&mut app);
    press(&mut app, " F0");
    at.borrow_mut().pattern = [1, 2];
    app.sync(std::time::Duration::ZERO);
    assert_eq!((app.decks[0].pattern, app.decks[1].pattern), (0, 2));
    // In the background it shows what plays, and < counts from there
    assert!(text(&draw(&mut app, 80, 24)).contains("BASS  2 "));
    press(&mut app, ">");
    assert_eq!(app.decks[0].queued, Some(2));
}

#[test]
fn a_stop_keeps_the_pattern_in_view_and_starts_with_it() {
    let log = std::rc::Rc::<std::cell::RefCell<Vec<String>>>::default();
    let mut app = app();
    let at = late(&mut app);
    app.connect(Box::new(Log(at, log.clone())));
    press(&mut app, " 8lle ");
    assert_eq!((app.decks[0].pattern, app.decks[0].held), (2, false));
    press(&mut app, "F ");
    assert_eq!(*log.borrow(), ["run [0, 0]", "run [2, 0]"]);
}

#[test]
fn bassline_keys_are_recorded_where_the_pattern_plays() {
    let log = std::rc::Rc::<std::cell::RefCell<Vec<String>>>::default();
    let ms = std::time::Duration::from_millis;
    let mut app = app();
    let at = late(&mut app);
    app.connect(Box::new(Log(at.clone(), log.clone())));
    press(&mut app, "i ");
    log.borrow_mut().clear();
    at.borrow_mut().step[0] = 5;
    app.sync(ms(0));
    press(&mut app, "sv");
    assert_eq!(app.song.bass[0][5], parse_bass("2a")[0]);
    // Past the middle of the step it belongs to the next one, which must not strike again
    app.sync(ms(100));
    press(&mut app, "d");
    assert_eq!(app.song.bass[0][6], parse_bass("4")[0]);
    assert_eq!(*log.borrow(), ["play 2", "play 4", "played 6"]);
    press(&mut app, ".");
    assert_eq!(app.song.bass[0][6], Step::REST);
    // Before the end it lands in the pattern that comes next
    app.run(Command::LoadSlot(4));
    at.borrow_mut().queued[0] = Some(4);
    at.borrow_mut().step[0] = 15;
    app.sync(ms(200));
    app.sync(ms(300));
    let last = app.song.bass[0];
    press(&mut app, "f");
    assert_eq!((app.song.bass[4][0], app.song.bass[0]), (parse_bass("5")[0], last));
    // One change for each note
    app.run(Command::Undo);
    assert_eq!(app.song.bass[4], Song::default().bass[4]);
}

#[test]
fn a_held_view_takes_notes_at_the_cursor_and_no_drums() {
    let mut app = app();
    let at = late(&mut app);
    at.borrow_mut().step = [9, 9];
    press(&mut app, " Fi");
    app.sync(std::time::Duration::ZERO);
    press(&mut app, "sd");
    assert_eq!(app.song.bass[0][..2], parse_bass("2 4")[..2]);
    press(&mut app, "0Fia");
    assert_eq!(app.song.drums, Song::default().drums);
    assert!(app.message.contains("Not recorded"));
}

#[test]
fn drifting_patterns_get_a_hint_and_can_be_realigned() {
    let log = std::rc::Rc::<std::cell::RefCell<Vec<String>>>::default();
    let mut app = app();
    let at = late(&mut app);
    app.connect(Box::new(Log(at, log.clone())));
    press(&mut app, "7%");
    assert!(app.message.contains("12 steps"), "{}", app.message);
    press(&mut app, "(((");
    assert!(app.message.contains("R realigns"));
    press(&mut app, "(");
    assert_eq!(app.message, "Last step is 12.");
    press(&mut app, "R R");
    assert_eq!(*log.borrow(), ["run [0, 0]", "realign"]);
}

#[test]
fn the_name_lights_up_with_an_audible_bass_drum() {
    let mut app = app();
    let pattern = app.sounding(Machine::Drums);
    app.song.drums[pattern][crate::song::BD] = 1;
    app.playback.step[Machine::Drums as usize] = Some(0);
    app.playback.running = false;
    assert!(!app.kicks());
    app.playback.running = true;
    assert!(app.kicks());
    app.song.voice_muted[crate::song::BD] = true;
    assert!(!app.kicks());
    app.song.voice_muted[crate::song::BD] = false;
    app.playback.step[Machine::Drums as usize] = Some(1);
    assert!(!app.kicks());
}

fn at_command(app: &App, target: Command) -> (u16, u16) {
    let (area, _) = *app.hits.iter().find(|(_, c)| *c == target).unwrap_or_else(|| panic!("{target:?}"));
    (area.x, area.y)
}

#[test]
fn the_edit_block_keeps_showing_the_step_it_changes() {
    let mut app = app();
    let at = late(&mut app);
    app.song.bass[0] = parse_bass("0 4");
    press(&mut app, "7 ");
    let lamps = |app: &mut App| {
        let buf = draw(app, 136, 34);
        [0, 4].map(|note| {
            let (area, _) = *app.hits.iter().find(|(_, c)| *c == Command::PlayNote(note)).unwrap();
            area.rows().flat_map(|r| r.columns()).any(|p| buf[(p.x, p.y)].symbol() == "●")
        })
    };
    app.sync(std::time::Duration::ZERO);
    assert_eq!(lamps(&mut app), [true, false]);
    at.borrow_mut().step[0] = 1;
    app.sync(std::time::Duration::ZERO);
    assert_eq!(lamps(&mut app), [false, true]);
    assert!(text(&draw(&mut app, 136, 34)).contains("STEP 1 "));
    // The pressed button looks the same wherever the pattern is
    let button = |app: &mut App, note| {
        let buf = draw(app, 136, 34);
        let (area, _) = *app.hits.iter().find(|(_, c)| *c == Command::PlayNote(note)).unwrap();
        let line = area.bottom() - 3;
        (area.x + 2..area.right() - 2).map(|x| buf[(x, line)].clone()).collect::<Vec<_>>()
    };
    let (c, e) = (button(&mut app, 0), button(&mut app, 4));
    app.decks[0].step = 1;
    assert_ne!(button(&mut app, 0), c);
    assert_ne!(button(&mut app, 4), e);
    app.decks[0].step = 0;
    let (x, y) = at_command(&app, Command::SetOctave(1));
    app.pointer(Pointer::Down, x, y);
    assert_eq!((app.song.bass[0][0].octave, app.song.bass[0][1].octave), (1, 0));
}

#[test]
fn a_click_on_the_mute_text_mutes_and_the_waiting_pattern_stays() {
    for keys in ["", "0"] {
        let mut app = app();
        app.connect(Box::new(Silent { queued: [None; 2] }));
        press(&mut app, keys);
        press(&mut app, " >>");
        app.sync(std::time::Duration::ZERO);
        let front = app.machine;
        draw(&mut app, 136, 34);
        let (x, y) = at_command(&app, Command::MuteOther);
        app.pointer(Pointer::Down, x + 1, y);
        assert_eq!((app.machine, app.song.machine_muted[front.other() as usize]), (front, true));
        let shown = text(&draw(&mut app, 136, 34));
        assert!(shown.contains("›3") && shown.contains(" MUTE "), "after {keys:?}");
    }
}

#[test]
fn a_name_picks_a_voice_and_its_lamp_mutes_it() {
    for (width, height) in [(80, 24), (136, 34)] {
        let mut app = app();
        press(&mut app, "0");
        draw(&mut app, width, height);
        let (x, y) = at_command(&app, Command::PickVoice(1));
        app.pointer(Pointer::Down, x + 2, y);
        app.pointer(Pointer::Down, x + 2, y);
        assert_eq!((app.voice, app.song.voice_muted[1]), (1, false));
        let (x, y) = at_command(&app, Command::Mute(4));
        app.pointer(Pointer::Down, x + 1, y);
        assert_eq!((app.voice, app.song.voice_muted[4]), (1, true));
    }
}

#[test]
fn undo_works_while_the_letters_play() {
    let mut app = app();
    let start = app.song;
    press(&mut app, "ias");
    assert_eq!(app.decks[0].step, 2);
    app.key(Key::Ctrl('z'));
    assert_eq!((app.decks[0].step, app.is_writing()), (1, true));
    app.key(Key::Ctrl('z'));
    assert_eq!(app.song, start);
    app.key(Key::Ctrl('y'));
    assert_ne!(app.song, start);
}

#[test]
fn the_wheel_turns_switches_the_track_and_the_length() {
    let mut app = app();
    draw(&mut app, 136, 34);
    click(&mut app, Pointer::Wheel(1), Command::Select(MUFFLER));
    assert_eq!(app.song.knobs[MUFFLER], 1);
    let before = app.song.chains[0].slots[2];
    click(&mut app, Pointer::Wheel(1), Command::PickLink(2));
    assert_eq!(app.song.chains[0].slots[2], before + 1);
    click(&mut app, Pointer::Wheel(-1), Command::ChangeLength(1));
    click(&mut app, Pointer::Down, Command::ChangeLength(-1));
    assert_eq!(app.song.timing[0][0].steps, 14);
}

#[test]
fn keys_on_the_screen_can_be_clicked() {
    let mut app = app();
    let start = app.song;
    press(&mut app, "7");
    draw(&mut app, 186, 50);
    click(&mut app, Pointer::Down, Command::Press(Key::Char('r')));
    assert_ne!(app.song, start);
    click(&mut app, Pointer::Down, Command::Press(Key::Char('?')));
    draw(&mut app, 186, 50);
    click(&mut app, Pointer::Down, Command::Press(Key::Char('z')));
    assert_eq!((app.song == start, &app.mode), (true, &Mode::Normal));
    // The sign for write mode ends it as well
    draw(&mut app, 186, 50);
    click(&mut app, Pointer::Down, Command::StartWriting);
    assert!(app.is_writing());
    click(&mut app, Pointer::Down, Command::StartWriting);
    assert!(!app.is_writing());
}

#[test]
fn a_shortened_key_bar_says_so() {
    let mut app = app();
    press(&mut app, "7");
    assert!(text(&draw(&mut app, 80, 24)).contains("…"));
    press(&mut app, "1");
    assert!(!text(&draw(&mut app, 136, 34)).contains("…"));
}

#[test]
fn the_status_line_says_what_is_there() {
    let mut app = app();
    app.song.bass[0] = parse_bass("3^as ~ -");
    press(&mut app, "7");
    assert!(text(&draw(&mut app, 136, 34)).contains("STEP 1  D#, octave up, accent, slide"));
    press(&mut app, "l");
    assert!(text(&draw(&mut app, 136, 34)).contains("STEP 2  tie"));
    press(&mut app, "8");
    assert!(text(&draw(&mut app, 136, 34)).contains("PATTERN 1  in view"));
    press(&mut app, "9");
    assert!(text(&draw(&mut app, 136, 34)).contains("SLOT 1 of 8  plays pattern 1"));
    press(&mut app, "05l");
    assert!(text(&draw(&mut app, 136, 34)).contains("Does nothing while DISTORTION is off"));
    press(&mut app, "h\n");
    assert_eq!(app.song.knobs[DISTORTION], 1);
}

#[test]
fn without_colours_the_cursor_and_the_loaded_pattern_differ() {
    use ratatui_core::style::Modifier;
    for (width, height) in SIZES {
        let mut app = app();
        press(&mut app, "8ll");
        let mut buf = draw(&mut app, width, height);
        let extra = Modifier::REVERSED | Modifier::UNDERLINED | Modifier::DIM;
        assert!(buf.content.iter().all(|c| !c.modifier.intersects(extra)), "colours need none of these");
        let theme = app.skin.theme();
        panelkit::remove_colours(&mut buf, &[theme.accent, theme.ink, panelkit::YELLOW]);
        // The row with the name in front, the keyboard has the numbers a second time
        let row = (0..height).find(|y| {
            let line: String = (0..width).map(|x| buf[(x, *y)].symbol()).collect();
            line.contains("PATTERN   1  2  3")
        });
        let look = |slot: usize| {
            let on_row = |(r, c): &&(Rect, Command)| Some(r.y) == row && *c == Command::LoadSlot(slot);
            let (number, _) = app.hits.iter().find(on_row).unwrap();
            let cells = [0, 1, 2].map(|i| buf[(number.x + i, number.y)].modifier & extra);
            assert!(cells.iter().all(|c| *c == cells[0]));
            cells[0]
        };
        let [loaded, other, cursor] = [0, 1, 2].map(look);
        assert_eq!(cursor, Modifier::REVERSED, "{width}x{height}");
        assert_eq!(other, Modifier::empty(), "{width}x{height}");
        assert!(loaded.contains(Modifier::REVERSED) && loaded != cursor, "{width}x{height}");
    }
}

#[test]
fn a_waiting_pattern_has_a_sign_in_front() {
    let mut app = app();
    app.connect(Box::new(Silent { queued: [None; 2] }));
    press(&mut app, " 8ll\n");
    app.sync(std::time::Duration::ZERO);
    assert!(text(&draw(&mut app, 136, 34)).contains("›3"));
}

#[test]
fn the_numbers_below_the_keys_pick_the_pattern() {
    let mut app = app();
    draw(&mut app, 136, 34);
    let numbers = |app: &App| app.hits.iter().filter(|(_, c)| *c == Command::LoadSlot(2)).count();
    assert_eq!(numbers(&app), 2, "one in the pattern row, one below the keys");
    press(&mut app, "i");
    draw(&mut app, 136, 34);
    assert_eq!(numbers(&app), 1, "letters while writing");
}

#[test]
fn undo_and_redo_put_the_cursor_where_writing_goes_on() {
    for (keys, back, next, line) in [("iav", "z", "s", "0 2"), ("ias", "zy", "d", "0 2 4")] {
        let mut app = app();
        app.song.bass[0] = parse_bass("");
        press(&mut app, keys);
        for c in back.chars() {
            app.key(Key::Ctrl(c));
        }
        press(&mut app, next);
        assert_eq!(app.song.bass[0], parse_bass(line), "{keys} {back} {next}");
    }
}

#[test]
fn the_lamp_holds_through_a_tie() {
    let mut app = app();
    let at = late(&mut app);
    app.song.bass[0] = parse_bass("4 ~ -");
    press(&mut app, "7 ");
    for (step, lit) in [(0, true), (1, true), (2, false)] {
        at.borrow_mut().step[0] = step;
        app.sync(std::time::Duration::ZERO);
        let buf = draw(&mut app, 136, 34);
        let (area, _) = *app.hits.iter().find(|(_, c)| *c == Command::PlayNote(4)).unwrap();
        let on = area.rows().flat_map(|r| r.columns()).any(|p| buf[(p.x, p.y)].symbol() == "●");
        assert_eq!(on, lit, "step {step}");
    }
}

#[test]
fn the_status_line_says_what_enter_does_to_a_pattern() {
    for (mode, run, says) in
        [(0, "", "Enter loads it"), (0, " ", "Enter plays it next"), (1, " ", "The track picks")]
    {
        let mut app = app();
        app.connect(Box::new(Silent { queued: [None; 2] }));
        app.song.knobs[MODE] = mode;
        app.song.bass[7] = parse_bass("0");
        press(&mut app, run);
        app.sync(std::time::Duration::ZERO);
        press(&mut app, "8lllllll");
        assert!(text(&draw(&mut app, 136, 34)).contains(says), "{says}");
    }
}

#[test]
fn every_section_has_one_label() {
    for (width, height) in [(80, 24), (112, 34), (136, 34)] {
        for keys in ["", "0"] {
            let mut app = app();
            press(&mut app, keys);
            draw(&mut app, width, height);
            for s in Section::ALL {
                let labels = app.hits.iter().filter(|(_, c)| *c == Command::Section(s as usize)).count();
                assert_eq!(labels, 1, "{} at {width}x{height}", s.name(app.machine));
            }
        }
    }
}

#[test]
fn the_arrows_walk_along_a_whole_row() {
    let rows = [
        &[Section::Sound, Section::Mods][..],
        &[Section::Select, Section::Clock, Section::Shape, Section::Out],
    ];
    for machine in Machine::ALL {
        for row in rows {
            let row: Vec<_> = row.iter().flat_map(|s| controls_of(machine, *s)).copied().collect();
            let mut app = app();
            app.run(Command::Front(machine));
            app.select(row[0]);
            // One more than there are, so the end holds
            let mut walk = |key: &str| -> Vec<_> {
                row.iter().map(|_| (app.selected_control().unwrap(), press(&mut app, key)).0).collect()
            };
            assert_eq!(walk("l"), row);
            assert_eq!(walk("h").into_iter().rev().collect::<Vec<_>>(), row);
        }
    }
}

#[test]
fn accent_is_a_switch_that_undo_leaves_alone() {
    let mut app = app();
    press(&mut app, "6ll");
    assert_eq!(app.selected_control(), Some(ACCENT_ALL));
    press(&mut app, "k");
    assert!(app.song.accents_all());
    press(&mut app, "2kz");
    assert!(app.song.accents_all());
    press(&mut app, "A");
    assert!(!app.song.accents_all());
    let session = app.session();
    assert!(!session.contains("accent_all"), "{session}");
    app.restore("curves = 2\naccent_all = true\n").unwrap();
    assert!(app.song.accents_all());
}
