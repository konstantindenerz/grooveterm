use super::Panel;
use crate::app::Command;
use crate::controls::*;
use crate::song::STEPS;
use panelkit::layout::{below, columns, inset, row, rows};
use panelkit::{BLACK, Ink, Paint};
use ratatui_core::layout::Rect;

const LABELS: u16 = 15;

impl Panel<'_> {
    /// Levels and mods on top, step keys for the chosen voice in the middle, all voices below.
    pub fn drumkit(&mut self, area: Rect) {
        let [top, fold_1, middle, fold_2, keys, fold_3, bottom] =
            rows(area, [(7, 1), (1, 0), (7, 1), (1, 0), (5, 0), (1, 0), (10, 4)]);
        for strip in [top, middle, bottom] {
            self.strip(strip);
        }
        for fold in [fold_1, fold_2, fold_3] {
            self.edge(fold);
        }

        let [_, voices, emblem, mods] = columns(top, [(1, 0), (54, 7), (12, 0), (45, 5)]);
        self.tag(voices, Section::Sound);
        self.tag(mods, Section::Mods);
        self.knobs(below(voices, 1), [DRUM_ACCENT, BD_LEVEL, SD_LEVEL, TOM_LEVEL, CYMBAL_LEVEL, HAT_LEVEL]);
        self.knobs(below(mods, 1), [BD_TUNE, BD_DECAY, SNAPPY, TOM_TUNE, HAT_DECAY]);
        self.emblem(emblem, Machine::Drums);

        let [upper, names] = rows(middle, [(6, 1), (1, 0)]);
        let split = |r| columns(r, [(1, 0), (14, 1), (22, 2), (20, 4), (13, 0), (28, 3), (13, 1), (1, 0)]);
        let [_, select, clock, display, distort, distortion, out, _] = split(upper);
        self.switches(select, [DRUM_MODE]);
        self.knobs(clock, [TEMPO, SHUFFLE]);
        self.display(inset(display, 0, 1));
        self.switches(distort, [DISTORTION]);
        self.knobs(distortion, [DIST_DRIVE, DIST_TONE, DIST_LEVEL]);
        self.knob(DRUM_VOLUME, out);
        let [_, select, clock, _, distort, _, out, _] = split(names);
        self.tag(select, Section::Select);
        self.tag(clock, Section::Clock);
        self.tag(distort, Section::Shape);
        self.tag(out, Section::Out);

        self.step_keys(keys);

        let [grid, bank] = rows(bottom, [(9, 1), (1, 0)]);
        self.drum_grid(grid, LABELS);
        self.patterns_and_track(bank);
    }

    fn step_keys(&mut self, area: Rect) {
        let t = self.theme;
        let app = self.app;
        let deck = app.decks[Machine::Drums as usize];
        let focused = app.is_focused(Machine::Drums, Section::Steps);
        let line = app.song.drums[deck.pattern][app.voice];

        self.buf.wash(area, BLACK);
        let run = Rect { x: area.x + 1, width: 13, ..area };
        self.buf.wash(run, t.hi);
        self.tag(run, Section::Steps);
        self.run_button(inset(below(run, 1), 1, 1), Ink::new(t.ink).bold());

        let width = area.width - LABELS;
        let cells = columns(Rect { x: area.x + LABELS, width, ..area }, [(width / STEPS as u16, 1); STEPS]);
        for (i, cell) in cells.into_iter().enumerate() {
            let on = line >> i & 1 == 1;
            let cursor = i == deck.step;
            self.buf.wash(cell, if i / 4 % 2 == 1 { t.lo } else { t.key });
            self.led(cell.x + 1, cell.y, app.playhead(Machine::Drums) == Some(i));
            let ink = match i < app.timing(Machine::Drums).steps {
                _ if cursor && focused => t.emphasis(),
                true => t.ink,
                false => t.dim.mix(t.lo, 0.65),
            };
            self.buf.text(cell.x + 3, cell.y, &(i + 1).to_string(), Ink::new(ink).bold());
            let key = inset(below(cell, 1), 1, 1);
            self.button(Rect { height: key.height - 1, ..key }, on);
            if cursor {
                let ink = Ink::new(if focused { t.accent } else { t.ink });
                let end = row(key, key.height - 1);
                self.buf.text(end.x, end.y, &"━".repeat(end.width as usize), ink);
            }
            self.hits.add(cell, Command::HitAt(app.voice, i));
        }
    }
}
