mod bassline;
pub mod canvas;
mod drumkit;
mod mini;
pub mod theme;
mod widgets;

use crate::app::{App, Mode};
use crate::controls::{CONTROLS, section};
use crate::song::{BASS, DRUMS, VOICES};
use canvas::{Canvas, Ink};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use theme::*;

const PANEL_W: i32 = 112;
const MINI_W: i32 = 23;
const FULL_W: i32 = PANEL_W + 1 + MINI_W;
const HEIGHT: i32 = 34;

const SECTIONS: [&str; 19] = [
    "", "SOUND", "MODS", "SELECT", "CLOCK", "SWEEP", "OUT", "STEPS", "PATTERN", "TRACK", //
    "VOICES", "MODS", "SELECT", "CLOCK", "DIST", "OUT", "STEPS", "PATTERN", "TRACK",
];

/// Letters shown on the controls in jump mode
pub const JUMP_KEYS: &str = "abcdefghijklmnopqrstuv";

/// What a click on an area does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Focus(usize),
    Select(usize),
    Knob(usize),
    Switch(usize, i32),
    AccentAll,
    RunStop,
    WriteMode,
    Note(i8),
    Gate(crate::song::Gate),
    Octave(i8),
    Accent(usize),
    Slide(usize),
    Step(usize),
    Voice(usize),
    Hit(usize, usize),
    Pattern(usize),
    Link(usize),
    Swap,
}

#[derive(Clone, Copy)]
pub struct Hit {
    pub area: Rect,
    pub act: Act,
}

struct Panel<'a> {
    app: &'a App,
    t: Theme,
    c: Canvas,
    hits: Vec<Hit>,
}

impl Panel<'_> {
    fn hit(&mut self, x: i32, y: i32, w: i32, h: i32, act: Act) {
        let area = Rect::new((x + self.c.ox) as u16, (y + self.c.oy) as u16, w as u16, h as u16);
        self.hits.push(Hit { area, act });
    }

    /// Two lines at the bottom: what is selected and which keys work here
    fn status(&mut self) {
        let app = self.app;
        let w = self.c.w;
        self.c.fill(0, HEIGHT - 2, w, 2, BLACK);
        let bright = if self.t.dark { self.t.led } else { WHITE };
        let y = HEIGHT - 2;
        let selected = match app.focus {
            _ if app.mode != Mode::Normal => None,
            17 => {
                let on =
                    app.song.drums[app.decks[DRUMS].pattern][app.voice] >> app.decks[DRUMS].step & 1 == 1;
                let muted = if app.song.voice_muted[app.voice] { ", voice muted" } else { "" };
                let title = format!("{} {}", VOICES[app.voice].1, app.decks[DRUMS].step + 1);
                Some((title, format!("{}{muted}", if on { "on" } else { "off" })))
            }
            f => app.selected_control(f).map(|i| {
                let k = &CONTROLS[i];
                let value = app.song.knobs[i];
                let shown = k.options.get(value as usize).map_or(value.to_string(), |o| o.to_string());
                (format!("{} {shown}", k.name), k.info.to_string())
            }),
        };
        match selected {
            Some((title, info)) => {
                self.c.put(2, y, &title, Ink::new(bright).bold());
                self.c.put(4 + title.len() as i32, y, &info, Ink::new(WHITE));
                let room = (w - title.len() as i32 - info.len() as i32 - 9).max(0) as usize;
                let message: String = app.message.chars().take(room).collect();
                let len = message.chars().count() as i32;
                self.c.put(w - 2 - len, y, &message, Ink::new(GREY));
            }
            None => self.c.put(2, y, &app.message, Ink::new(GREY)),
        }

        self.c.put(2, y + 1, key_hints(app), Ink::new(WHITE));
        let other = if app.on_drums() { "0 bassline   ? help" } else { "0 drums   ? help" };
        self.c.put(w - 2 - other.len() as i32, y + 1, other, Ink::new(GREY));
    }

    fn jump_letters(&mut self) {
        let first = if self.app.on_drums() { 11 } else { 1 };
        let controls = (first..first + 6).flat_map(section);
        for (i, letter) in controls.zip(JUMP_KEYS.to_uppercase().chars()) {
            let k = &CONTROLS[*i];
            let (x, y) = if k.is_switch() {
                (k.x + k.name.len() as i32, k.y)
            } else {
                (k.x + k.width() / 2 - 2, k.y + 2)
            };
            self.c.put(x, y, &format!(" {letter} "), Ink::new(BLACK).on(YELLOW).bold());
        }
    }

    fn help(&mut self) {
        const LINES: [&str; 17] = [
            "0   other machine (also H L, Shift+←→)   M mute it",
            "1-9 section    Tab next      Space run/stop",
            "f   jump: every control shows a letter",
            "+ - tempo      z Z undo/redo   A accent every note",
            "v look         T case   D dark   b smiley or 303",
            "",
            "Knobs     ←→ picks, ↑↓ turns, Backspace resets",
            "Switches  ↑↓ picks, ←→ sets",
            "Bassline  a accent  s slide  o octave  t tie  i write",
            "Drums     a accent  m mute  e fill  c clear  i tap",
            "Pattern   Enter loads, at the bar end if running",
            "          y copy  p paste  r random",
            "Track     Enter switches pattern and track mode",
            "",
            "h j k l work like the arrows, J K turn by 10",
            "The mouse drags knobs and sets steps",
            "q quits",
        ];
        let (w, h) = (58, LINES.len() as i32 + 4);
        let (x, y) = ((self.c.w - w) / 2, (HEIGHT - h) / 2);
        self.c.fill(x, y, w, h, BLACK);
        self.c.put(x + 3, y + 1, "HELP", Ink::new(ORANGE).bold());
        for (i, line) in LINES.iter().enumerate() {
            self.c.put(x + 3, y + 3 + i as i32, line, Ink::new(WHITE));
        }
    }
}

fn key_hints(app: &App) -> &'static str {
    match (app.mode, app.focus) {
        (Mode::Jump, _) => "type a letter to jump   Esc cancel",
        (Mode::Write, f) if f > 10 => {
            "a bass  s snare  d low tom  f high tom  g cymbal  h clap  j open  k closed   records while running   Esc done"
        }
        (Mode::Write, _) => {
            "a w s e d f t g y h u j k  play and advance   . rest   Backspace back   Esc done"
        }
        (_, 7) => "←→ step  ↑↓ pitch  Enter on/off  a accent  s slide  o octave  t tie  i write  r random",
        (_, 17) => {
            "←→ step  ↑↓ voice  Enter on/off  a accent  m mute  e every 4/2/1  c clear  i tap  r random"
        }
        (_, f) => match f % 10 {
            3 | 5 if f != 15 => "↑↓ switch  ←→ position  Backspace reset  f jump",
            8 => "←→ select  Enter load  y copy  p paste  r random",
            9 => "←→ slot  ↑↓ pattern  n new  x delete  Enter track mode",
            _ => "←→ knob  ↑↓ turn  Shift+↑↓ by 10  Backspace reset  f jump",
        },
    }
}

/// Draws the front panels and returns the areas that react to the mouse.
pub fn draw(frame: &mut Frame, app: &App) -> Vec<Hit> {
    let area = frame.area();
    let both = area.width as i32 >= FULL_W;
    let w = if both { FULL_W } else { PANEL_W };
    if (area.width as i32) < w || (area.height as i32) < HEIGHT {
        let text = format!("needs {PANEL_W}x{HEIGHT} characters, this is {}x{}", area.width, area.height);
        frame.render_widget(text, area);
        return vec![];
    }

    let mut p =
        Panel { app, t: Theme::new(app.case, app.look), c: Canvas::new(w, HEIGHT, BLACK), hits: vec![] };
    // Bassline on the left, drums on the right. The one in use gets the room
    let main_x = if both && app.on_drums() { MINI_W + 1 } else { 0 };
    p.c.ox = main_x;
    if app.on_drums() {
        p.drumkit()
    } else {
        p.bassline()
    }
    if app.mode == Mode::Jump {
        p.jump_letters();
    }
    if both {
        p.c.ox = if app.on_drums() { 0 } else { PANEL_W + 1 };
        p.mini(if app.on_drums() { BASS } else { DRUMS });
        p.hit(0, 0, MINI_W, HEIGHT - 2, Act::Swap);
    }
    p.c.ox = main_x;
    if app.song.machine_muted[if app.on_drums() { DRUMS } else { BASS }] {
        p.c.put(105, 14, " MUTE ", Ink::new(WHITE).on(p.t.accent).bold());
    }
    p.c.ox = 0;
    p.status();
    if app.mode == Mode::Help {
        p.help();
    }
    if app.half_blocks {
        p.c.without_sextants();
    }

    let (left, top) = ((area.width - w as u16) / 2, (area.height - HEIGHT as u16) / 2);
    let buffer = frame.buffer_mut();
    for (i, cell) in p.c.cells.iter().enumerate() {
        let (x, y) = (left + (i as i32 % w) as u16, top + (i as i32 / w) as u16);
        let color = |c: canvas::Rgb| Color::Rgb(c[0].round() as u8, c[1].round() as u8, c[2].round() as u8);
        let out = &mut buffer[(x, y)];
        out.set_char(cell.ch).set_fg(color(cell.fg)).set_bg(color(cell.bg));
        if cell.bold {
            out.modifier.insert(Modifier::BOLD);
        }
    }
    for h in &mut p.hits {
        h.area.x += left;
        h.area.y += top;
    }
    p.hits
}
