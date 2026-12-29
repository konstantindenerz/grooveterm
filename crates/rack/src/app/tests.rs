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
                press(&mut app, if CONTROLS[*i].is_switch() { "j" } else { "l" });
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
    let keys = "hjklHLJK\n\x08aosxtrnypmecbvTDAMZz+-?.iq\x1b ";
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
