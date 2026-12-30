use super::Panel;
use crate::app::Command;
use crate::controls::*;
use crate::song::{STEPS, VOICES};
use panelkit::layout::{columns, even_rows, inset, row, rows};
use panelkit::{Ink, Meter, Paint, Rgb, WHITE};
use ratatui_core::layout::Rect;

const BASS_METERS: [(&str, usize); 6] = [
    ("CUT", CUTOFF),
    ("RES", RESO),
    ("ENV", ENVELOPE),
    ("DEC", NORMAL_DECAY),
    ("ACC", ACCENT),
    ("VOL", VOLUME),
];
const DRUM_METERS: [(&str, usize); 6] = [
    ("BD", BD_LEVEL),
    ("SD", SD_LEVEL),
    ("LT/HT", TOM_LEVEL),
    ("CY/CP", CYMBAL_LEVEL),
    ("OH/CH", HAT_LEVEL),
    ("VOL", DRUM_VOLUME),
];

impl Panel<'_> {
    /// Narrow view of the machine in the background. It keeps running and shows what plays.
    pub fn background_machine(&mut self, area: Rect, machine: Machine) {
        let t = self.theme;
        let song = &self.app.song;
        let muted = song.machine_muted[machine as usize];
        // The shares add up to six as in front, so the upper strips are equally high
        let [top, fold_1, middle, fold_2, bottom] = rows(area, [(7, 1), (1, 0), (13, 3), (1, 0), (10, 2)]);
        for strip in [top, middle, bottom] {
            self.strip(strip);
        }
        self.edge(fold_1);
        self.edge(fold_2);

        self.buf.text(area.x + 1, area.y, " 0 ", Ink::new(t.hi).on(t.ink).bold());
        self.buf.text(area.x + 5, area.y, &machine.name().to_uppercase(), Ink::new(t.ink).bold());
        self.emblem(top, machine);

        let line = row(middle, 1);
        let title = if song.in_track_mode(machine) { "TRACK" } else { "PATTERN" };
        self.buf.text(line.x + 2, line.y, title, Ink::new(t.dim).bold());
        let number = format!(" {} ", self.app.sounding(machine) + 1);
        self.buf.text(line.x + 10, line.y, &number, Ink::new(t.hi).on(t.ink).bold());
        if let Some(next) = self.app.decks[machine as usize].queued {
            let ink = Ink::new(t.emphasis()).bold();
            self.buf.text(line.x + 13, line.y, &format!("›{}", next + 1), ink);
        }
        if muted {
            self.buf.text(line.x + 16, line.y, " MUTE ", Ink::new(WHITE).on(t.accent).bold());
        }
        let timing = song.timing[machine as usize][self.app.sounding(machine)];
        if timing != Default::default() {
            let line = row(middle, 2);
            let scale = if timing.triplets { "triplets" } else { "" };
            let text = format!("last {}  {scale}", timing.steps);
            self.buf.text(line.x + 2, line.y, &text, Ink::new(t.dim));
        }
        let [_, steps, _] = rows(middle, [(3, 0), (9, 1), (1, 0)]);
        match machine {
            Machine::Bass => self.small_roll(inset(steps, 3, 3)),
            Machine::Drums => self.small_grid(inset(steps, 2, 2), muted),
        }

        let [_, meters, _, keys, steps] = rows(bottom, [(1, 0), (6, 1), (1, 0), (1, 0), (1, 0)]);
        let table = [BASS_METERS, DRUM_METERS][machine as usize];
        for ((name, i), cell) in table.into_iter().zip(even_rows::<6>(inset(meters, 2, 2))) {
            let turn = CONTROLS[i].turn(song.knobs[i]);
            self.put(Meter::new(&t, name, "", turn).faded(muted).pinned(self.is_pinned(i)), cell);
        }
        self.buf.text(keys.x + 2, keys.y, "0 front", Ink::new(t.ink).bold());
        self.buf.text(keys.x + 11, keys.y, if muted { "M unmute" } else { "M mute" }, Ink::new(t.ink));
        self.hits.add(Rect { x: keys.x + 10, width: 11, ..keys }, Command::MuteOther);
        self.buf.text(steps.x + 2, steps.y, "<   >  pattern", Ink::new(t.ink));
        for (x, by) in [(1, -1), (5, 1)] {
            self.hits.add(Rect { x: steps.x + x, width: 3, ..steps }, Command::QueueOther(by));
        }
    }

    /// The machine in the background as one line, where there is no room for more.
    pub fn background_line(&mut self, area: Rect) {
        let t = self.theme;
        let app = self.app;
        let machine = app.machine.other();
        let deck = app.decks[machine as usize];
        let silent = app.song.machine_muted[machine as usize];
        let name = if silent { "MUTE" } else { ["BASS", "DRUM"][machine as usize] };
        let ink = if silent { Ink::new(WHITE).on(t.accent) } else { Ink::new(t.dim) };
        self.buf.text(area.x, area.y, name, ink.bold());
        self.hits.add(Rect { width: 4, ..area }, Command::Swap);
        self.buf.text(
            area.x + 5,
            area.y,
            &format!(" {} ", app.sounding(machine) + 1),
            Ink::new(t.hi).on(t.ink).bold(),
        );
        self.hits.add(Rect { x: area.x + 5, width: 5, ..area }, Command::QueueOther(1));
        if let Some(next) = deck.queued {
            self.buf.text(area.x + 8, area.y, &format!("›{}", next + 1), Ink::new(t.emphasis()).bold());
        }
        if machine == Machine::Drums {
            for (v, (short, _)) in VOICES.iter().enumerate().skip(1) {
                let cell = Rect { x: area.x + 8 + v as u16 * 3, width: 3, ..area };
                let muted = app.song.voice_muted[v];
                let ink = if muted { Ink::new(WHITE).on(t.accent) } else { Ink::new(t.ink) };
                self.buf.text(cell.x, cell.y, short, ink.bold());
                self.hits.add(cell, Command::Mute(v));
            }
        }
    }

    fn small_roll(&mut self, area: Rect) {
        let t = self.theme;
        let width = area.width / STEPS as u16 * STEPS as u16;
        let area = Rect { x: area.x + (area.width - width) / 2, width, ..area };
        let [roll, accents, slides, locks] = rows(area, [(6, 1), (1, 0), (1, 0), (1, 0)]);
        let cells = |r| columns(r, [(width / STEPS as u16, 1); STEPS]);
        let n = self.app.sounding(Machine::Bass);
        self.piano_roll(n, cells(roll));
        let song = &self.app.song;
        let steps = song.timing[Machine::Bass as usize][n].steps;
        for (i, step) in song.bass[n].iter().enumerate().take(steps) {
            let (accent, slide) = (step.is_note() && step.accent, step.is_note() && step.slide);
            let (a, s) = (cells(accents)[i], cells(slides)[i]);
            let ink = Ink::new(if accent { t.emphasis() } else { t.dim });
            self.buf.text(a.x, a.y, if accent { "●" } else { "·" }, ink);
            let line = if slide { "━".repeat(s.width as usize) } else { "·".into() };
            self.buf.text(s.x, s.y, &line, Ink::new(if slide { t.ink } else { t.dim }));
            let (l, locked) = (cells(locks)[i], !song.locks[n][i].is_empty());
            let ink = Ink::new(if locked { t.emphasis() } else { t.dim });
            self.buf.text(l.x, l.y, if locked { "◆" } else { "·" }, ink);
        }
    }

    fn small_grid(&mut self, area: Rect, machine_muted: bool) {
        let t = self.theme;
        let app = self.app;
        let pattern = app.song.drums[app.sounding(Machine::Drums)];
        let steps = app.song.timing[Machine::Drums as usize][app.sounding(Machine::Drums)].steps;
        let grid = inset(area, 3, 0);
        for (v, line) in even_rows::<{ VOICES.len() }>(area).into_iter().enumerate() {
            let silent = machine_muted || app.song.voice_muted[v];
            let name = match (app.song.voice_muted[v], silent) {
                (true, _) => Ink::new(WHITE).on(t.accent),
                (_, true) => Ink::new(t.dim),
                _ => Ink::new(t.ink),
            };
            self.buf.text(line.x, line.y, VOICES[v].0, name.bold());
            if v > 0 {
                self.hits.add(Rect { width: 3, ..line }, Command::Mute(v));
            }
            let line = Rect { x: grid.x, width: grid.width, ..row(line, 0) };
            let cells = columns(line, [(1, 1); STEPS]);
            let band = |i: usize| match i {
                _ if i >= steps => None,
                _ if app.playback.step[1] == Some(i) => Some(t.lo.mix(t.ink, 0.3)),
                _ if i % 4 == 0 => Some(t.slot(0.12, 0.35)),
                _ => None,
            };
            self.bands(&cells, band);
            for (i, cell) in cells.into_iter().enumerate().take(steps) {
                let on = pattern[v] >> i & 1 == 1;
                let playing = app.playback.step[1] == Some(i);
                let ink = if !on || silent {
                    t.dim
                } else if playing && t.dark {
                    WHITE
                } else if playing || pattern[0] >> i & 1 == 1 {
                    t.emphasis()
                } else {
                    t.ink
                };
                self.buf.text(
                    cell.x + (cell.width.max(1) - 1) / 2,
                    cell.y,
                    if on { "●" } else { "·" },
                    Ink::new(ink).bold(),
                );
            }
        }
    }

    /// Colours behind single characters. In cells of two columns the character has no middle to stand
    /// in, so the colour reaches half a column to either side of it.
    fn bands(&mut self, cells: &[Rect], color: impl Fn(usize) -> Option<Rgb>) {
        for (i, cell) in cells.iter().enumerate() {
            let Some(here) = color(i) else { continue };
            if cell.width != 2 {
                self.buf.wash(*cell, here);
                continue;
            }
            self.buf.wash(Rect { width: 1, ..*cell }, here);
            if i == 0 || color(i - 1).is_none() {
                self.buf.text(cell.x - 1, cell.y, "▐", Ink::new(here));
            }
            self.buf.text(cell.x + 1, cell.y, "▌", Ink::new(here).on(color(i + 1)));
        }
    }
}
