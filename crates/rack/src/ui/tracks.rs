//! Step rows, grids and pattern rows, shared by the big, the compact and the background view.

use super::Panel;
use crate::app::Command;
use crate::controls::{Machine, Section};
use crate::song::*;
use panelkit::layout::{below, columns, even_rows, row, rows};
use panelkit::{BLACK, Dot, Ink, Pad, Paint, RED, Rgb, Tag, WHITE};
use ratatui_core::layout::Rect;

const NAMES: [&str; 13] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B", "C"];
const LOWEST: i32 = -12;
const RANGE: f32 = 36.0;

pub fn note_name(note: i8) -> &'static str {
    NAMES[note as usize]
}

fn label(step: &Step) -> String {
    let high_c = if step.note == 12 { "'" } else { "" };
    let octave = ["↓", "", "↑"][(step.octave + 1) as usize];
    format!(" {:<3}", format!("{}{high_c}{octave}", note_name(step.note)))
}

/// Height and accent of what sounds on each step. A tie holds on to its note.
fn melody(pattern: &BassPattern) -> [Option<(f32, bool)>; STEPS] {
    let mut last = None;
    pattern.map(|step| {
        match step.gate {
            Gate::Note => last = Some(((step.semitone() - LOWEST) as f32 / RANGE, step.accent)),
            Gate::Rest => last = None,
            Gate::Tie => {}
        }
        last
    })
}

/// Sixteen cells with a thin gap after each beat.
pub fn step_cells(area: Rect) -> [Rect; STEPS] {
    let gap = (area.width >= STEPS as u16 * 6 + 3) as u16;
    let beats = columns(area, [(4 * (area.width / STEPS as u16), 1); 4]);
    let mut cells = [Rect::ZERO; STEPS];
    for (b, beat) in beats.into_iter().enumerate() {
        let beat = Rect { width: beat.width - if b < 3 { gap } else { 0 }, ..beat };
        cells[b * 4..][..4].copy_from_slice(&columns(beat, [(beat.width / 4, 1); 4]));
    }
    cells
}

impl Panel<'_> {
    /// Notes of a pattern as a curve, one cell for each step.
    pub fn piano_roll(&mut self, n: usize, cells: [Rect; STEPS]) {
        let paper = self.theme.trace();
        let pattern = self.app.song.bass[n];
        let steps = self.app.song.timing[0][n].steps;
        let playhead = self.app.playback.step[0].filter(|_| self.app.sounding(Machine::Bass) == n);
        for (i, (cell, note)) in cells.into_iter().zip(melody(&pattern)).enumerate() {
            let playing = playhead == Some(i);
            self.buf.wash(cell, if playing { BLACK.mix(paper, 0.35) } else { BLACK });
            let Some((height, accent)) = note.filter(|_| i < steps) else { continue };
            let top = ((1.0 - height) * (cell.height as f32 * 4.0 - 2.0)).round() as i32;
            let dot = if accent { Dot::Color(RED) } else { Dot::On };
            self.buf.dots(cell, paper, |_, b| if b == top || b == top + 1 { dot } else { Dot::Off });
        }
    }

    /// Numbers, notes, accents, slides and locks. Extra height goes to a curve of the melody.
    pub fn bass_steps(&mut self, area: Rect, label_width: u16) {
        let t = self.theme;
        let app = self.app;
        let [numbers, roll, notes, accents, slides, locks] =
            rows(area, [(1, 0), (0, 1), (1, 0), (1, 0), (1, 0), (1, 0)]);
        for (line, name) in [(notes, "NOTE"), (accents, "ACCENT"), (slides, "SLIDE"), (locks, "LOCK")] {
            self.buf.text(line.x + 2, line.y, name, Ink::new(t.dim).bold());
        }
        self.tag(Rect { x: numbers.x + 2, width: label_width - 2, ..numbers }, Section::Steps);
        let cells = |line: Rect| {
            let width = line.width.saturating_sub(label_width + 1);
            step_cells(Rect { x: line.x + label_width, width, ..line })
        };
        if !roll.is_empty() {
            self.piano_roll(self.app.decks[0].pattern, cells(roll));
            self.buf.text(roll.x + 2, roll.y, "PITCH", Ink::new(t.dim).bold());
        }

        let deck = app.decks[Machine::Bass as usize];
        let pattern = app.song.bass[deck.pattern];
        let focused = app.is_focused(Machine::Bass, Section::Steps);
        let steps = app.timing(Machine::Bass).steps;
        for (i, step) in pattern.iter().enumerate() {
            let at = |line: Rect| cells(line)[i];
            let note = step.is_note();
            let playing = app.playhead(Machine::Bass) == Some(i);
            // Steps behind the last one stay readable but fade
            let fade = |ink: Rgb| if i < steps { ink } else { ink.mix(t.lo, 0.65) };

            let c = at(numbers);
            self.led(c.x, c.y, playing);
            self.buf.text(c.x + 1, c.y, &format!("{:>2}", i + 1), Ink::new(fade(t.ink)).bold_if(playing));
            self.hits.add(c, Command::PickStep(i));

            let c = at(notes);
            let text = match step.gate {
                Gate::Note => label(step),
                Gate::Tie => " ━━ ".into(),
                Gate::Rest => " ·  ".into(),
            };
            let plain = Ink::new(fade(if note { t.ink } else { t.dim })).bold_if(note);
            self.buf.text(c.x, c.y, &text, self.cursor(deck.step == i, focused, plain));
            self.hits.add(c, Command::PickStep(i));

            let c = at(accents);
            let accent = note && step.accent;
            let ink = Ink::new(fade(if accent { t.emphasis() } else { t.dim })).bold();
            self.buf.text(c.x + 1, c.y, if accent { "●" } else { "·" }, ink);
            self.hits.add(c, Command::AccentAt(i));

            let c = at(slides);
            let before = pattern[(i + steps - 1) % steps];
            if note && step.slide {
                let next = if i + 1 < STEPS { cells(slides)[i + 1].x } else { c.right() };
                self.buf.text(c.x + 1, c.y, &"━".repeat((next - c.x) as usize), Ink::new(fade(t.ink)));
            } else if before.is_note() && before.slide {
                self.buf.text(c.x + 1, c.y, "╸", Ink::new(fade(t.ink)));
            } else {
                self.buf.text(c.x + 1, c.y, "·", Ink::new(fade(t.dim)));
            }
            self.hits.add(c, Command::SlideAt(i));

            let c = at(locks);
            let (text, ink) = match app.locks(i).iter().count() {
                0 => ("·".into(), t.dim),
                1 => ("◆".into(), t.emphasis()),
                n => (format!("◆{n}"), t.emphasis()),
            };
            self.buf.text(c.x + 1, c.y, &text, Ink::new(fade(ink)));
            self.hits.add(c, Command::PickStep(i));
        }
    }

    /// One row for each voice, with its name in front.
    pub fn drum_grid(&mut self, area: Rect, label_width: u16) {
        let t = self.theme;
        let app = self.app;
        let deck = app.decks[Machine::Drums as usize];
        let pattern = app.song.drums[deck.pattern];
        let focused = app.is_focused(Machine::Drums, Section::Steps);
        let steps = app.timing(Machine::Drums).steps;
        for (v, line) in even_rows::<{ VOICES.len() }>(area).into_iter().enumerate() {
            let selected = app.voice == v;
            let muted = app.song.voice_muted[v];
            let middle = line.y + (line.height.max(1) - 1) / 2;
            let plain = Ink::new(if muted { t.dim } else { t.ink }).bold_if(!muted);
            let ink = self.cursor(selected, focused, plain);
            self.buf.text(line.x + 1, middle, &format!(" {:<11}", VOICES[v].1), ink);
            let status = line.x + 13;
            if muted {
                self.buf.text(status, middle, "M", Ink::new(t.emphasis()).bold());
            } else {
                self.led(
                    status,
                    middle,
                    app.playhead(Machine::Drums).is_some_and(|s| pattern[v] >> s & 1 == 1),
                );
            }
            self.hits.add(Rect { width: label_width, ..line }, Command::PickVoice(v));
            self.hits.add(Rect { x: status - 1, width: 3, ..line }, Command::Mute(v));

            let width = line.width - label_width;
            let cells =
                columns(Rect { x: line.x + label_width, width, ..line }, [(width / STEPS as u16, 1); STEPS]);
            for (i, cell) in cells.into_iter().enumerate() {
                let on = pattern[v] >> i & 1 == 1;
                let playing = app.playhead(Machine::Drums) == Some(i);
                let accented = v > 0 && pattern[0] >> i & 1 == 1;

                // Beats and rows get slightly different shades
                let beat = i / 4 % 2 == 0;
                let stripe = if v % 2 == 1 { 0.05 } else { 0.0 };
                let (light, dark) = if beat { (0.12, 0.3) } else { (0.0, 0.0) };
                let slot = t.slot(0.1 + stripe + light, 0.25 + stripe + dark);
                let lit = slot.mix(t.ink, 0.35);

                let (paper, ink) = if focused && selected && i == deck.step {
                    (t.accent, WHITE)
                } else {
                    let ink = match (on, muted) {
                        (false, _) => t.dim,
                        (_, true) => lit,
                        _ if playing => WHITE,
                        _ if accented => t.emphasis(),
                        _ => t.ink,
                    };
                    if i < steps {
                        (if playing { lit } else { slot }, ink)
                    } else {
                        (t.lo, ink.mix(t.lo, 0.65))
                    }
                };
                let pad = Rect { width: cell.width.saturating_sub(1), ..cell };
                self.put(Pad { paper, ink, on }, pad);
                self.hits.add(cell, Command::HitAt(v, i));
            }
        }
    }

    /// The numbers of all patterns. Signs mark the one that waits, and the one that plays if it is not
    /// the one in view.
    pub fn pattern_row(&mut self, area: Rect) {
        let t = self.theme;
        let app = self.app;
        let deck = *app.deck();
        let focused = app.is_focused(app.machine, Section::Patterns);
        self.tag(area, Section::Patterns);
        for i in 0..PATTERNS {
            let plain = Ink::new(if deck.queued == Some(i) { t.accent } else { t.ink }).bold();
            let ink = if focused && deck.slot == i {
                self.cursor(true, true, plain)
            } else {
                self.cursor(deck.pattern == i, false, plain)
            };
            self.number(area, "PATTERN", i, i, ink, Command::LoadSlot(i));
            let sign = match () {
                _ if deck.queued == Some(i) => "›",
                _ if app.sounding(app.machine) == i && deck.pattern != i => "▸",
                _ => continue,
            };
            let x = area.x + Tag::width("PATTERN") + 1 + i as u16 * 3;
            // On a cursor the sign takes the colour of the number
            let ink = if focused && deck.slot == i || deck.pattern == i {
                ink
            } else {
                Ink::new(t.emphasis()).bold()
            };
            self.buf.text(x, area.y, sign, ink);
        }
    }

    /// The chain of patterns that track mode follows.
    pub fn track_row(&mut self, area: Rect) {
        let t = self.theme;
        let app = self.app;
        let deck = *app.deck();
        let focused = app.is_focused(app.machine, Section::Track);
        let active = app.song.in_track_mode(app.machine);
        self.tag(area, Section::Track);
        for (i, p) in app.song.chains[app.machine as usize].as_slice().iter().enumerate() {
            let sounding = app.playback.running && active && deck.chain_pos == i;
            let plain = Ink::new(if active { t.ink } else { t.dim });
            let ink = if focused && deck.link == i {
                self.cursor(true, true, plain)
            } else {
                self.cursor(sounding, false, plain)
            };
            self.number(area, "TRACK", i, *p as usize, ink, Command::PickLink(i));
        }
    }

    fn number(&mut self, area: Rect, title: &str, i: usize, n: usize, ink: Ink, command: Command) {
        let x = area.x + Tag::width(title) + 1 + i as u16 * 3;
        let cell = Rect { x, width: 3, ..row(area, 0) }.intersection(area);
        if cell.width == 3 {
            self.buf.text(x, area.y, &format!(" {} ", n + 1), ink);
            self.hits.add(cell, command);
        }
    }

    pub fn patterns_and_track(&mut self, area: Rect) {
        let [_, patterns, _, timing, _, track, _] =
            columns(area, [(2, 0), (37, 0), (2, 0), (15, 0), (1, 1), (53, 0), (2, 1)]);
        self.pattern_row(patterns);
        self.timing_sign(timing);
        self.track_row(track);
    }

    /// Last step and scale, at the right end of the row.
    pub fn timing_sign(&mut self, area: Rect) {
        const WIDTH: u16 = 15;
        let t = self.theme;
        let timing = self.app.timing(self.app.machine);
        let area = Rect { x: area.right().saturating_sub(WIDTH), width: WIDTH, ..row(area, 0) };
        let short = timing.steps < STEPS;
        let ink = Ink::new(if short { t.ink } else { t.dim }).bold_if(short);
        self.buf.text(area.x, area.y, &format!("LAST {}", timing.steps), ink);
        // Like a knob: the left half turns down, the right half up
        self.hits.add(Rect { width: 4, ..area }, Command::ChangeLength(-1));
        self.hits.add(Rect { x: area.x + 4, width: 4, ..area }, Command::ChangeLength(1));
        let sign = Rect { x: area.x + 8, width: 7, ..area };
        let ink = self.cursor(timing.triplets, false, Ink::new(t.dim));
        self.buf.text(sign.x, sign.y, "TRIPLET", ink);
        self.hits.add(sign, Command::ToggleTriplets);
    }

    pub fn run_button(&mut self, area: Rect, ink: Ink) {
        self.buf.text(area.x, area.y, "RUN/STOP", ink);
        self.led(area.x + 9, area.y, self.app.playback.beat());
        self.button(below(area, 1), self.app.playback.running);
        self.hits.add(area, Command::RunStop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tie_holds_the_note() {
        let m = melody(&parse_bass("12a ~ - ~ 0_"));
        assert_eq!(m[0], m[1]);
        assert_eq!((m[2], m[3]), (None, None));
        assert_eq!(m[4], Some((0.0, false)));
    }

    #[test]
    fn step_cells_do_not_overlap() {
        for width in 64..200 {
            let cells = step_cells(Rect::new(3, 0, width, 1));
            assert!(cells.windows(2).all(|c| c[0].right() <= c[1].x && c[0].width >= 4), "{width}");
            assert!(cells[15].right() <= 3 + width);
        }
    }
}
