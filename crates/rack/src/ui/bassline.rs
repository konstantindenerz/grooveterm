use super::canvas::Ink;
use super::theme::{BLACK, Case, WHITE};
use super::widgets::Sprite;
use super::{Act, PANEL_W, Panel};
use crate::app::Mode;
use crate::controls::section;
use crate::song::{BASS, Gate, STEPS, Step};

const NAMES: [&str; 13] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B", "C"];
const WHITE_KEYS: [i8; 8] = [0, 2, 4, 5, 7, 9, 11, 12];
/// White key to the right of each black key, and its note
const BLACK_KEYS: [(i32, i8); 5] = [(1, 1), (2, 3), (4, 6), (5, 8), (6, 10)];

fn label(step: &Step) -> String {
    let high_c = if step.note == 12 { "'" } else { "" };
    let octave = ["↓", "", "↑"][(step.octave + 1) as usize];
    format!(" {:<3}", format!("{}{high_c}{octave}", NAMES[step.note as usize]))
}

impl Panel<'_> {
    pub fn bassline(&mut self) {
        let t = self.t;
        self.strip(0, 7, PANEL_W);
        self.edge(7, PANEL_W);
        self.strip(8, 7, PANEL_W);
        for (x, y, s) in [(1, 0, 1), (68, 0, 2), (1, 14, 3), (16, 14, 4), (76, 14, 5), (99, 14, 6)] {
            self.tag(x, y, s);
            for i in section(s) {
                self.control(*i);
            }
        }
        self.sprite(Sprite::Bassline(self.app.badge()), 56, 2);
        self.scope(37, 8);

        let all = self.app.song.accent_all;
        self.c.fill(87, 14, 10, 1, if all { t.accent } else { t.slot(0.16, 0.4) });
        self.c.put(88, 14, "ACCENT", Ink::new(if all { WHITE } else { t.ink }).bold());
        self.led(95, 14, all);
        self.hit(87, 14, 10, 1, Act::AccentAll);

        self.keyboard_bay();
        self.step_lane();
        self.bank(31, BASS);
    }

    fn keyboard_bay(&mut self) {
        let t = self.t;
        let app = self.app;
        let printed = t.case == Case::Modded;
        let (block, block_ink) = if printed { (t.zone, t.zone_ink) } else { (t.hi, t.ink) };

        self.edge(15, PANEL_W);
        self.c.fill(0, 16, PANEL_W, 9, t.lo);
        self.c.fill(1, 16, PANEL_W - 2, 9, BLACK);

        self.c.fill(2, 16, 13, 8, t.hi);
        self.tag(2, 16, 7);
        self.c.fill(2, 18, 13, 6, block);
        self.c.put(3, 18, "RUN/STOP", Ink::new(block_ink).bold());
        self.led(12, 18, app.beat());
        self.button(3, 19, 11, 3, app.playing);
        self.hit(3, 18, 11, 4, Act::RunStop);
        if app.mode == Mode::Write {
            self.c.put(3, 23, "WRITE MODE", Ink::new(WHITE).on(t.accent).bold());
        } else {
            self.c.put(3, 23, "i = WRITE", Ink::new(if printed { block_ink } else { t.dim }));
        }
        self.hit(3, 23, 11, 1, Act::WriteMode);

        let pattern = &app.song.bass[app.decks[BASS].pattern];
        let writing = app.mode == Mode::Write;
        let shown = pattern[app.step.filter(|_| !writing).unwrap_or(app.decks[BASS].step)];
        self.keys(17, shown.is_note().then_some(shown.note));
        self.time_block(&shown);

        self.c.fill(99, 16, 11, 9, block);
        let step = app.decks[BASS].step;
        self.c.put(102, 16, "BACK", Ink::new(block_ink).bold());
        self.button(101, 17, 7, 2, false);
        self.hit(99, 16, 11, 3, Act::Step((step + STEPS - 1) % STEPS));
        self.c.put(102, 19, "NEXT", Ink::new(block_ink).bold());
        self.button(101, 20, 7, 3, false);
        self.hit(99, 19, 11, 5, Act::Step((step + 1) % STEPS));
    }

    fn keys(&mut self, left: i32, lit: Option<i8>) {
        let t = self.t;
        let name = Ink::new(t.zone_ink).on(t.zone).bold();
        self.c.fill(left, 17, 56, 7, t.key);
        self.c.fill(left, 16, 56, 1, t.zone);
        for (i, note) in WHITE_KEYS.into_iter().enumerate() {
            let x = left + i as i32 * 7;
            if i > 0 {
                for y in 17..24 {
                    self.c.put(x, y, "▏", Ink::new(t.separator));
                }
            }
            self.c.center(x, 7, 16, NAMES[note as usize], name);
            self.led(x + 3, 20, lit == Some(note));
            self.button(x + 2, 21, 3, 2, lit == Some(note));
            let ink = match (self.app.decks[BASS].pattern == i, t.dark, t.case) {
                (true, true, _) => WHITE,
                (true, false, _) => t.led,
                (_, _, Case::Modded) => t.ink,
                (_, true, _) => t.led,
                _ => t.accent,
            };
            self.c.put(x + 3, 23, &(i + 1).to_string(), Ink::new(ink).bold());
            self.hit(x, 17, 7, 7, Act::Note(note));
        }
        for (i, note) in BLACK_KEYS {
            let x = left + i * 7 - 2;
            self.c.fill(x, 16, 5, 4, t.zone);
            self.c.center(x, 5, 16, NAMES[note as usize], name);
            self.led(x + 2, 17, lit == Some(note));
            self.button(x + 1, 18, 3, 2, lit == Some(note));
            self.hit(x, 16, 5, 4, Act::Note(note));
        }
    }

    fn time_block(&mut self, shown: &Step) {
        let t = self.t;
        let step = self.app.decks[BASS].step;
        self.c.fill(75, 16, 23, 8, t.hi);
        self.c.put(76, 16, "TIME", Ink::new(t.ink).bold());
        for (x, name, gate) in [(76, "NOTE", Gate::Note), (84, "TIE", Gate::Tie), (91, "REST", Gate::Rest)] {
            self.led(x, 17, shown.gate == gate);
            self.c.put(x + 2, 17, name, Ink::new(t.ink));
            self.hit(x, 17, 6, 1, Act::Gate(gate));
        }
        let note = shown.is_note();
        let plain = Ink::new(t.ink).bold();
        let print = Ink::new(t.zone_ink).on(t.zone).bold();
        for (x, name, on, ink, act) in [
            (76, "DOWN", shown.octave < 0, plain, Act::Octave(-1)),
            (81, "UP", shown.octave > 0, plain, Act::Octave(1)),
            (87, "ACC", shown.accent, print, Act::Accent(step)),
            (92, "SLIDE", shown.slide, print, Act::Slide(step)),
        ] {
            self.led(x + 2, 19, note && on);
            self.button(x + 1, 20, 3, 2, note && on);
            self.c.center(x, 5, 22, name, ink);
            self.hit(x, 19, 5, 4, act);
        }
    }

    fn step_lane(&mut self) {
        let t = self.t;
        let app = self.app;
        self.edge(25, PANEL_W);
        self.strip(26, 6, PANEL_W);
        for (i, name) in ["STEP", "NOTE", "ACCENT", "SLIDE"].into_iter().enumerate() {
            self.c.put(2, 26 + i as i32, name, Ink::new(t.dim).bold());
        }
        let pattern = app.song.bass[app.decks[BASS].pattern];
        let focused = app.focus == 7;
        for (i, step) in pattern.iter().enumerate() {
            let x = 11 + i as i32 * 6 + i as i32 / 4;
            let playing = app.step == Some(i);
            let cursor = app.decks[BASS].step == i;
            let note = step.is_note();
            self.led(x, 26, playing);
            self.c.put(x + 1, 26, &format!("{:>2}", i + 1), Ink::new(t.ink).bold_if(playing));

            let text = match step.gate {
                Gate::Note => label(step),
                Gate::Tie => " ━━ ".into(),
                Gate::Rest => " ·  ".into(),
            };
            let ink = match (cursor, focused) {
                (true, true) => Ink::new(WHITE).on(t.accent),
                (true, false) => Ink::new(t.hi).on(t.ink),
                _ => Ink::new(if note { t.ink } else { t.dim }),
            };
            self.c.put(x, 27, &text, ink.bold_if(note));

            let accent = note && step.accent;
            let ink = Ink::new(if accent { self.emphasis() } else { t.dim });
            self.c.put(x + 1, 28, if accent { "●" } else { "·" }, ink.bold());

            let before = pattern[(i + STEPS - 1) % STEPS];
            let arrives = before.is_note() && before.slide;
            let (line, ink) = if note && step.slide {
                (if i % 4 == 3 { "━━━━━━" } else { "━━━━━" }, t.ink)
            } else if arrives {
                ("╸", t.ink)
            } else {
                ("·", t.dim)
            };
            self.c.put(x + 1, 29, line, Ink::new(ink));

            self.hit(x, 26, 6, 2, Act::Step(i));
            self.hit(x, 28, 6, 1, Act::Accent(i));
            self.hit(x, 29, 6, 1, Act::Slide(i));
        }
    }
}
