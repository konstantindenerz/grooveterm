use super::canvas::{Dot, Ink, mix};
use super::theme::{BLACK, RED, WHITE};
use super::widgets::Sprite;
use super::{MINI_W, Panel};
use crate::controls::*;
use crate::song::{BASS, DRUMS, Gate, STEPS, VOICES};

const BASS_BARS: [(&str, usize); 6] = [
    ("CUT", CUTOFF),
    ("RES", RESO),
    ("ENV", ENVELOPE),
    ("DEC", NORMAL_DECAY),
    ("ACC", ACCENT),
    ("VOL", VOLUME),
];
const DRUM_BARS: [(&str, usize); 6] = [
    ("BD", BD_LEVEL),
    ("SD", SD_LEVEL),
    ("TOM", TOM_LEVEL),
    ("CYM", CYMBAL_LEVEL),
    ("HAT", HAT_LEVEL),
    ("VOL", DRUM_VOLUME),
];

impl Panel<'_> {
    /// Narrow view of the machine in the background. It keeps running and shows what plays.
    pub fn mini(&mut self, machine: usize) {
        let t = self.t;
        let app = self.app;
        let muted = app.song.machine_muted[machine];
        self.strip(0, 7, MINI_W);
        self.edge(7, MINI_W);
        self.strip(8, 13, MINI_W);
        self.edge(21, MINI_W);
        self.strip(22, 10, MINI_W);

        self.c.put(1, 0, " 0 ", Ink::new(t.hi).on(t.ink).bold());
        self.c.put(5, 0, ["BASSLINE", "DRUMS"][machine], Ink::new(t.ink).bold());
        let sprite = if machine == BASS { Sprite::Bassline(app.badge()) } else { Sprite::Drums };
        self.sprite(sprite, 6, 1);

        let title = if app.song.in_track_mode(machine) { "TRACK" } else { "PATTERN" };
        self.c.put(2, 9, title, Ink::new(t.dim).bold());
        let number = format!(" {} ", app.decks[machine].pattern + 1);
        self.c.put(10, 9, &number, Ink::new(t.hi).on(t.ink).bold());
        if muted {
            self.c.put(15, 9, " MUTE ", Ink::new(WHITE).on(t.accent).bold());
        }

        if machine == BASS {
            self.piano_roll()
        } else {
            self.hit_map(muted)
        }
        for (i, (name, knob)) in [BASS_BARS, DRUM_BARS][machine].into_iter().enumerate() {
            let y = 23 + i as i32;
            let filled = (app.song.knobs[knob] as f32 / 99.0 * 11.0).round() as usize;
            self.c.put(2, y, name, Ink::new(t.dim).bold());
            self.c.put(8, y, &"━".repeat(filled), Ink::new(if muted { t.dim } else { t.ink }));
            self.c.put(8 + filled as i32, y, &"─".repeat(11 - filled), Ink::new(t.dim));
        }
        self.c.put(2, 30, "0 open", Ink::new(t.ink).bold());
        self.c.put(11, 30, if muted { "M unmute" } else { "M mute" }, Ink::new(t.ink));
    }

    fn piano_roll(&mut self) {
        let t = self.t;
        let pattern = self.app.song.bass[self.app.decks[BASS].pattern];
        let paper = if t.dark { t.ink } else { t.hi };
        self.c.fill(4, 11, 16, 7, BLACK);
        if let Some(step) = self.app.step {
            self.c.fill(4 + step as i32, 11, 1, 7, mix(BLACK, paper, 0.35));
        }
        // A tie draws on at the height of its note
        let mut heights = [None; STEPS];
        let mut last = None;
        for (height, step) in heights.iter_mut().zip(&pattern) {
            match step.gate {
                Gate::Note => {
                    let y = (25.0 - (step.semitone() + 12) as f32 * 23.0 / 36.0).round() as i32;
                    last = Some((y, step.accent));
                }
                Gate::Rest => last = None,
                Gate::Tie => {}
            }
            *height = last;
        }
        self.c.dots(4, 11, 16, 7, paper, |a, b| match heights[a as usize / 2] {
            Some((y, accent)) if b == y || b == y + 1 => {
                if accent {
                    Dot::Color(RED)
                } else {
                    Dot::On
                }
            }
            _ => Dot::Off,
        });
        for (i, step) in pattern.iter().enumerate() {
            let x = 4 + i as i32;
            let (accent, slide) = (step.is_note() && step.accent, step.is_note() && step.slide);
            let ink = Ink::new(if accent { self.emphasis() } else { t.dim });
            self.c.put(x, 18, if accent { "●" } else { "·" }, ink);
            self.c.put(x, 19, if slide { "━" } else { "·" }, Ink::new(if slide { t.ink } else { t.dim }));
        }
    }

    fn hit_map(&mut self, machine_muted: bool) {
        let t = self.t;
        let app = self.app;
        let pattern = app.song.drums[app.decks[DRUMS].pattern];
        for (v, (short, _)) in VOICES.iter().enumerate() {
            let y = 11 + v as i32;
            let silent = machine_muted || app.song.voice_muted[v];
            self.c.put(2, y, short, Ink::new(if silent { t.dim } else { t.ink }).bold());
            for i in 0..STEPS {
                let on = pattern[v] >> i & 1 == 1;
                let playing = app.step == Some(i);
                let ink = if !on || silent {
                    t.dim
                } else if playing && t.dark {
                    WHITE
                } else if playing || pattern[0] >> i & 1 == 1 {
                    self.emphasis()
                } else {
                    t.ink
                };
                let bg = if playing {
                    Some(mix(t.lo, t.ink, 0.3))
                } else {
                    (i % 4 == 0).then(|| t.slot(0.12, 0.35))
                };
                self.c.put(5 + i as i32, y, if on { "●" } else { "·" }, Ink::new(ink).on(bg).bold());
            }
        }
    }
}
