use super::Panel;
use crate::app::Command;
use crate::controls::{Machine, Section};
use panelkit::layout::{below, columns, inset, row, rows};
use panelkit::{Ink, Paint};
use ratatui_core::layout::Rect;

impl Panel<'_> {
    /// One machine without knobs and keys, for small terminals.
    pub fn compact(&mut self, area: Rect) {
        let t = self.theme;
        let machine = self.app.machine;
        let [top, fold, bottom] = rows(area, [(10, 0), (1, 0), (11, 1)]);
        self.strip(top);
        self.edge(fold);
        self.strip(bottom);

        let [_, left, middle, right] = columns(top, [(1, 0), (27, 1), (27, 1), (25, 1)]);
        let rest = self.meters(inset(left, 0, 2), Section::Sound);
        self.meters(rest, Section::Clock);
        let rest = self.meters(inset(middle, 0, 2), Section::Mods);
        let side = self.meters(inset(right, 0, 1), Section::Select);
        let side = self.meters(side, Section::Shape);
        // The bassline has more mods and two controls at the output, so they change places with RUN
        let rest = match machine {
            Machine::Bass => {
                self.meters(side, Section::Out);
                rest
            }
            Machine::Drums => {
                self.meters(rest, Section::Out);
                side
            }
        };
        let run = match machine {
            // Its tag is at the steps
            Machine::Bass => row(rest, 0),
            Machine::Drums => {
                self.tag(row(rest, 0), Section::Steps);
                inset(row(rest, 0), 12, 0)
            }
        };
        self.led(run.x, run.y, self.app.playback.beat());
        self.buf.text(run.x + 2, run.y, "RUN", Ink::new(t.ink).bold());
        self.hits.add(run, Command::RunStop);
        let last = row(below(rest, 1), 0);
        self.timing_sign(Rect { width: last.width + 1, ..last });
        if machine == Machine::Bass {
            self.accent_all(inset(row(rest, 0), 13, 0));
        }
        self.mute_sign(Rect { width: area.width + 1, ..top });

        let [steps, patterns, track] = rows(bottom, [(9, 1), (1, 0), (1, 0)]);
        match machine {
            Machine::Bass => self.bass_steps(steps, 12),
            Machine::Drums => self.drum_grid(steps, 15),
        }
        self.pattern_row(inset(patterns, 1, 0));
        self.background_line(Rect { x: area.right() - 36, width: 35, ..patterns });
        self.track_row(inset(track, 1, 0));
    }
}
