use super::canvas::{Ink, mix};
use super::theme::{BLACK, WHITE};
use super::widgets::Sprite;
use super::{Act, PANEL_W, Panel};
use crate::controls::section;
use crate::song::{DRUMS, STEPS, VOICES};

const GRID_X: i32 = 15;
const GRID_Y: i32 = 22;

impl Panel<'_> {
    /// Levels and mods on top, sixteen step keys for the chosen voice, all voices below.
    pub fn drumkit(&mut self) {
        self.strip(0, 7, PANEL_W);
        self.edge(7, PANEL_W);
        self.strip(8, 7, PANEL_W);
        for (x, y, s) in [(1, 0, 11), (68, 0, 12), (1, 14, 13), (16, 14, 14), (67, 14, 15), (99, 14, 16)] {
            self.tag(x, y, s);
            for i in section(s) {
                self.control(*i);
            }
        }
        self.sprite(Sprite::Drums, 56, 2);
        self.scope(37, 8);
        self.step_keys();
        self.edge(21, PANEL_W);
        self.strip(22, 10, PANEL_W);
        for v in 0..VOICES.len() {
            self.voice_row(v);
        }
        self.bank(31, DRUMS);
    }

    fn step_keys(&mut self) {
        let t = self.t;
        let app = self.app;
        let deck = app.decks[DRUMS];
        let focused = app.focus == 17;
        let row = app.song.drums[deck.pattern][app.voice];

        self.edge(15, PANEL_W);
        self.c.fill(0, 16, PANEL_W, 5, BLACK);
        self.c.fill(1, 16, 13, 5, t.hi);
        self.tag(1, 16, 17);
        self.c.put(2, 17, "RUN/STOP", Ink::new(t.ink).bold());
        self.led(11, 17, app.beat());
        self.button(2, 18, 11, 3, app.playing);
        self.hit(1, 17, 13, 4, Act::RunStop);

        for i in 0..STEPS {
            let x = GRID_X + i as i32 * 6;
            let on = row >> i & 1 == 1;
            let cursor = i == deck.step;
            self.c.fill(x, 16, 6, 5, if i / 4 % 2 == 1 { t.lo } else { t.key });
            self.led(x + 1, 16, on || app.step == Some(i));
            let ink = if cursor && focused { self.emphasis() } else { t.ink };
            self.c.put(x + 3, 16, &(i + 1).to_string(), Ink::new(ink).bold());
            self.button(x + 1, 17, 4, 3, on);
            if cursor {
                self.c.put(x + 1, 20, "━━━━", Ink::new(if focused { t.accent } else { t.ink }));
            }
            self.hit(x, 16, 6, 5, Act::Hit(app.voice, i));
        }
    }

    fn voice_row(&mut self, v: usize) {
        let t = self.t;
        let app = self.app;
        let deck = app.decks[DRUMS];
        let pattern = app.song.drums[deck.pattern];
        let y = GRID_Y + v as i32;
        let focused = app.focus == 17;
        let selected = app.voice == v;
        let muted = app.song.voice_muted[v];

        let name = match (selected, focused) {
            (true, true) => Ink::new(WHITE).on(t.accent),
            (true, false) => Ink::new(t.hi).on(t.ink),
            _ => Ink::new(if muted { t.dim } else { t.ink }),
        };
        self.c.put(1, y, &format!(" {:<11}", VOICES[v].1), name.bold_if(!muted));
        if muted {
            self.c.put(13, y, "M", Ink::new(self.emphasis()).bold());
        } else {
            self.led(13, y, app.step.is_some_and(|s| pattern[v] >> s & 1 == 1));
        }
        self.hit(1, y, 13, 1, Act::Voice(v));

        for i in 0..STEPS {
            let x = GRID_X + i as i32 * 6;
            let on = pattern[v] >> i & 1 == 1;
            let playing = app.step == Some(i);
            let accented = v > 0 && pattern[0] >> i & 1 == 1;

            // Beats and rows get slightly different shades
            let beat = i / 4 % 2 == 0;
            let row = if v % 2 == 1 { 0.05 } else { 0.0 };
            let slot =
                t.slot(0.1 + row + if beat { 0.12 } else { 0.0 }, 0.25 + row + if beat { 0.3 } else { 0.0 });
            let lit = mix(slot, t.ink, 0.35);
            let ink = if muted {
                lit
            } else if playing {
                WHITE
            } else if accented {
                self.emphasis()
            } else {
                t.ink
            };

            let bg = if playing { lit } else { slot };
            if focused && selected && i == deck.step {
                self.c.put(x, y, if on { " ●●● " } else { "  ·  " }, Ink::new(WHITE).on(t.accent).bold());
            } else if on {
                self.c.put(x, y, " ●●● ", Ink::new(ink).on(bg).bold());
            } else {
                self.c.put(x, y, "  ·  ", Ink::new(t.dim).on(bg));
            }
            self.hit(x, y, 6, 1, Act::Hit(v, i));
        }
    }
}
