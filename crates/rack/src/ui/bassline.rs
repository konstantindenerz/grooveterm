use super::Panel;
use super::tracks::note_name;
use crate::app::Command;
use crate::controls::*;
use crate::keymap::PIANO;
use crate::song::{Gate, Step};
use panelkit::layout::{below, center, columns, inset, row, rows};
use panelkit::{BLACK, Ink, Paint, WHITE};
use ratatui_core::layout::Rect;

const WHITE_KEYS: [i8; 8] = [0, 2, 4, 5, 7, 9, 11, 12];
/// White key to the right of each black key, and its note
const BLACK_KEYS: [(usize, i8); 5] = [(1, 1), (2, 3), (4, 6), (5, 8), (6, 10)];

impl Panel<'_> {
    pub fn bassline(&mut self, area: Rect) {
        let [top, fold_1, middle, fold_2, keys, fold_3, bottom] =
            rows(area, [(7, 1), (1, 0), (7, 1), (1, 0), (9, 1), (1, 0), (6, 3)]);
        for strip in [top, middle, bottom] {
            self.strip(strip);
        }
        for fold in [fold_1, fold_2, fold_3] {
            self.edge(fold);
        }

        let [_, sound, emblem, mods] = columns(top, [(1, 0), (54, 7), (12, 0), (45, 5)]);
        self.tag(sound, Section::Sound);
        self.tag(mods, Section::Mods);
        self.knobs(below(sound, 1), [TUNE, CUTOFF, RESO, ENVELOPE, DECAY, ACCENT]);
        self.knobs(below(mods, 1), [SOFT_ATTACK, NORMAL_DECAY, ACCENT_DECAY, TRACKING, DRIVE]);
        self.emblem(emblem, Machine::Bass);

        // The names are below the controls here, next to the keys
        let [upper, names] = rows(middle, [(6, 1), (1, 0)]);
        let split = |r| {
            columns(
                r,
                [(1, 0), (14, 1), (22, 2), (17, 4), (11, 1), (13, 1), (10, 1), (11, 1), (12, 1), (1, 0)],
            )
        };
        let [_, select, clock, display, slide, sweep, fm, out, muffler, _] = split(upper);
        self.switches(select, [SUB_OSC, WAVEFORM, MODE]);
        self.knobs(clock, [TEMPO, SHUFFLE]);
        self.display(inset(display, 0, 1));
        self.knob(SLIDE, slide);
        self.switches(sweep, [SWEEP_SPEED, ACCENT_SWEEP]);
        self.knob(FILTER_FM, fm);
        self.knob(VOLUME, out);
        // Right of the volume, as on the hardware
        self.switches(muffler, [MUFFLER]);
        self.accent_all(row(below(muffler, muffler.height / 2), 0));
        let [_, select, clock, _, slide, sweep, fm, out, _, _] = split(names);
        self.tag(select, Section::Select);
        self.tag(clock, Section::Clock);
        self.tag(sweep, Section::Shape);
        // These two belong to the mods above, whatever stands between them
        self.tag(slide, Section::Mods);
        self.tag(fm, Section::Mods);
        self.tag(out, Section::Out);

        self.keyboard_bay(keys);

        let [steps, bank] = rows(bottom, [(5, 1), (1, 0)]);
        self.bass_steps(steps, 12);
        self.patterns_and_track(bank);
    }

    fn keyboard_bay(&mut self, area: Rect) {
        let t = self.theme;
        let app = self.app;
        let [block, block_ink] = t.block;
        self.buf.wash(area, BLACK);
        for x in [area.x, area.right().saturating_sub(1)] {
            self.buf.wash(Rect { x, width: 1, ..area }, t.lo);
        }
        let [_, run, _, keys, _, time, _, transport, _] = columns(
            Rect { height: area.height - 1, ..area },
            [(2, 0), (13, 1), (2, 0), (56, 8), (2, 0), (23, 2), (1, 0), (11, 1), (2, 0)],
        );

        self.buf.wash(run, block);
        let [_, button, write] = rows(inset(run, 1, 1), [(1, 0), (6, 1), (1, 0)]);
        self.run_button(Rect { height: button.height - 1, ..button }, Ink::new(block_ink).bold());
        let (text, ink) = match app.is_writing() {
            true if app.plays_along(Machine::Bass) => ("RECORDING", Ink::new(WHITE).on(t.accent).bold()),
            true => ("WRITE MODE", Ink::new(WHITE).on(t.accent).bold()),
            false => ("i = WRITE", Ink::new(block_ink.mix(block, 0.1))),
        };
        self.buf.text(write.x, write.y, text, ink);
        self.hits.add(write, Command::StartWriting);

        let deck = app.decks[Machine::Bass as usize];
        // The buttons show the step they change, the lamps above the keys what sounds
        let note = |step: Step| step.is_note().then_some(step.note);
        let pattern = app.song.bass[deck.pattern];
        let shown = pattern[deck.step];
        let sounds = if app.playback.running && !app.is_writing() {
            // A tie holds the note before it
            let start = |at: usize| (0..=at).rev().map(|i| pattern[i]).find(|s| s.gate != Gate::Tie);
            app.playhead(Machine::Bass).and_then(start).and_then(note)
        } else {
            note(shown)
        };
        self.keys(keys, note(shown), sounds);
        self.time_block(time, &shown);

        let transport = Rect { height: area.height, ..transport };
        self.buf.wash(transport, block);
        let last = app.timing(Machine::Bass).steps;
        let steps = [("BACK", (deck.step + last - 1) % last), ("NEXT", (deck.step + 1) % last)];
        for ((name, step), cell) in steps.into_iter().zip(rows(transport, [(3, 1), (6, 1)])) {
            self.buf.centered(row(cell, 0), name, Ink::new(block_ink).bold());
            let height = (cell.height - 1).min(cell.width / 2);
            self.button(Rect { height, ..inset(below(cell, 1), 2, 2) }, false);
            self.hits.add(cell, Command::PickStep(step));
        }
    }

    fn keys(&mut self, area: Rect, pressed: Option<i8>, sounds: Option<i8>) {
        let t = self.theme;
        let [zone, zone_ink] = t.zone;
        let name = Ink::new(zone_ink).on(zone).bold();
        let letter = |note: i8| PIANO[note as usize..][..1].to_uppercase();
        let writing = self.app.is_writing();
        let black_height = area.height / 2;
        self.buf.wash(area, t.key);
        self.buf.wash(row(area, 0), zone);

        let keys = columns(area, [(area.width / 8, 1); 8]);
        for (i, (note, key)) in WHITE_KEYS.into_iter().zip(keys).enumerate() {
            if i > 0 {
                for line in below(key, 1).rows() {
                    self.buf.text(line.x, line.y, "▏", Ink::new(t.separator));
                }
            }
            self.buf.centered(row(key, 0), note_name(note), name);
            let front = below(key, black_height);
            let middle = key.x + key.width / 2;
            self.led(middle, front.y, sounds == Some(note));
            let button = Rect { height: front.height - 2, ..inset(below(front, 1), 2, 2) };
            self.button(button, pressed == Some(note));
            self.hits.add(key, Command::PlayNote(note));
            // As on the hardware the numbers below the keys pick the pattern
            let line = row(below(key, key.height - 1), 0);
            if writing {
                self.buf.text(middle, line.y, &letter(note), Ink::new(t.emphasis()).bold());
            } else {
                let current = self.app.decks[Machine::Bass as usize].pattern == i;
                let ink = Ink::new(if current { t.emphasis() } else { t.ink }).bold();
                self.buf.text(middle, line.y, &(i + 1).to_string(), ink);
                self.hits.add(line, Command::LoadSlot(i));
            }
        }
        for (i, note) in BLACK_KEYS {
            let width = (area.width / 8 * 5 / 7) | 1;
            let key = Rect { x: keys[i].x - width / 2, width, height: black_height, ..area };
            self.buf.wash(key, zone);
            self.buf.centered(row(key, 0), note_name(note), name);
            self.led(key.x + width / 2, key.y + 1, sounds == Some(note));
            self.button(inset(below(key, 2), 1, 1), pressed == Some(note));
            if writing {
                let ink = Ink::new(t.emphasis()).bold();
                self.buf.text(key.x + width / 2, key.bottom(), &letter(note), ink);
            }
            self.hits.add(key, Command::PlayNote(note));
        }
    }

    fn time_block(&mut self, area: Rect, shown: &Step) {
        let t = self.theme;
        let [zone, zone_ink] = t.zone;
        let step = self.app.decks[Machine::Bass as usize].step;
        self.buf.wash(area, t.hi);
        self.buf.text(area.x + 1, area.y, "TIME", Ink::new(t.ink).bold());
        let number = format!("STEP {}", step + 1);
        let x = area.right().saturating_sub(number.len() as u16 + 1);
        self.buf.text(x, area.y, &number, Ink::new(t.dim).bold());
        let gates = [("NOTE", Gate::Note), ("TIE", Gate::Tie), ("REST", Gate::Rest)];
        let line = inset(row(area, 1), 1, 0);
        for ((name, gate), cell) in gates.into_iter().zip(columns(line, [(8, 1), (7, 1), (7, 1)])) {
            self.led(cell.x, cell.y, shown.gate == gate);
            self.buf.text(cell.x + 2, cell.y, name, Ink::new(t.ink));
            self.hits.add(cell, Command::SetGate(gate));
        }

        let note = shown.is_note();
        let plain = Ink::new(t.ink).bold();
        let print = Ink::new(zone_ink).on(zone).bold();
        let [_, down, up, _, accent, slide, _] =
            columns(below(area, 3), [(1, 0), (5, 1), (5, 1), (1, 0), (5, 1), (5, 1), (1, 0)]);
        for (cell, name, on, ink, command) in [
            (down, "DOWN", shown.octave < 0, plain, Command::SetOctave(-1)),
            (up, "UP", shown.octave > 0, plain, Command::SetOctave(1)),
            (accent, "ACC", shown.accent, print, Command::AccentAt(step)),
            (slide, "SLIDE", shown.slide, print, Command::SlideAt(step)),
        ] {
            let on = note && on;
            self.led(cell.x + cell.width / 2, cell.y, on);
            let height = cell.height.saturating_sub(3);
            self.button(center(Rect { height, ..below(cell, 1) }, cell.width - 2, height), on);
            self.buf.centered(row(cell, height + 1), name, ink);
            self.hits.add(cell, command);
        }
    }
}
