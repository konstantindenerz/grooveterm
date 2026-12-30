use super::Panel;
use crate::app::Command;
use crate::controls::{ACCENT_ALL, CONTROLS, Section, controls_of};
use crate::keymap::JUMP;
use panelkit::layout::{even_columns, row, rows};
use panelkit::{BLACK, Button, Ink, Knob, Meter, Paint, Switch, WHITE, YELLOW};
use ratatui_core::layout::Rect;

const SWITCH_WIDTH: u16 = 12;

impl Panel<'_> {
    fn is_selected(&self, i: usize) -> bool {
        self.app.selected_control() == Some(i)
            || self.app.is_writing() && self.app.records(i) && self.app.lock_knob == i
    }

    pub fn is_pinned(&self, i: usize) -> bool {
        self.app.pinned == Some(i)
    }

    pub fn knobs<const N: usize>(&mut self, area: Rect, knobs: [usize; N]) {
        for (i, cell) in knobs.into_iter().zip(even_columns::<N>(area)) {
            self.knob(i, cell);
        }
    }

    pub fn knob(&mut self, i: usize, area: Rect) {
        let k = &CONTROLS[i];
        let value = self.app.knob(i);
        let (theme, text) = (self.theme, k.show(value));
        self.put(
            Knob::new(&theme, k.name, &text, k.turn(value))
                .selected(self.is_selected(i))
                .pinned(self.is_pinned(i)),
            area,
        );
        self.hits.add(area, Command::Grab(i));
        self.controls.push((i, Rect { y: area.y + area.height / 2, width: area.width - 1, ..area }));
    }

    /// Switches of a section on top of each other.
    pub fn switches<const N: usize>(&mut self, area: Rect, switches: [usize; N]) {
        let area = Rect { width: SWITCH_WIDTH.min(area.width), ..area };
        for (i, cell) in switches.into_iter().zip(rows(area, [(2, 1); N])) {
            let k = &CONTROLS[i];
            let (theme, at) = (self.theme, self.app.song.knobs[i] as usize);
            self.put(
                Switch::new(&theme, k.name, k.options, at)
                    .selected(self.is_selected(i))
                    .pinned(self.is_pinned(i)),
                cell,
            );
            self.hits.add(row(cell, 0), Command::Select(i));
            for j in 0..k.options.len() {
                let slot = Switch::position_area(cell, j, k.options.len());
                self.hits.add(slot, Command::Set(i, j as i32));
            }
            let end = k.name.len() as u16;
            self.controls.push((i, Rect { x: cell.x + end, width: 4, ..cell }));
        }
    }

    /// All controls of a section as one line each, below its tag.
    pub fn meters(&mut self, area: Rect, section: Section) -> Rect {
        self.tag(row(area, 0), section);
        let mut line = area;
        // ACCENT stands next to RUN, there is no line left for it
        for i in controls_of(self.app.machine, section).iter().filter(|i| **i != ACCENT_ALL) {
            line = row(Rect { y: line.y + 1, ..area }, 0);
            let k = &CONTROLS[*i];
            let value = self.app.knob(*i);
            let (theme, text) = (self.theme, k.show(value));
            let selected = self.is_selected(*i);
            self.put(
                Meter::new(&theme, k.name, &text, k.turn(value))
                    .selected(selected)
                    .pinned(self.is_pinned(*i)),
                line,
            );
            let next = Command::Set(*i, (value + 1) % (k.max + 1));
            self.hits.add(line, if k.is_switch() { next } else { Command::Grab(*i) });
            // On the value, so the name stays readable
            self.controls.push((*i, Rect { x: line.right() - 3, width: 3, ..line }));
        }
        let used = line.y + 1 - area.y;
        Rect { y: line.y + 1, height: area.height.saturating_sub(used), ..area }
    }

    pub fn button(&mut self, area: Rect, down: bool) {
        let theme = self.theme;
        self.put(Button::new(&theme, down), area);
    }

    /// Lit sign that accents every note.
    pub fn accent_all(&mut self, area: Rect) {
        let t = self.theme;
        let on = self.app.song.accents_all();
        let area = Rect { width: area.width.min(12), ..area };
        self.buf.wash(area, if on { t.accent } else { t.slot(0.16, 0.4) });
        let ink = Ink::new(if on { WHITE } else { t.ink });
        self.buf.text(area.x + 1, area.y, "A", ink.bold());
        let name = if self.is_selected(ACCENT_ALL) { Ink::new(WHITE).on(t.accent) } else { ink };
        self.buf.text(area.x + 3, area.y, "ACCENT", name.bold());
        self.led(area.x + 10, area.y, on);
        self.hits.add(area, Command::Set(ACCENT_ALL, (!on).into()));
        self.controls.push((ACCENT_ALL, Rect { x: area.x + 9, width: 3, ..area }));
    }

    pub fn jump_letters(&mut self) {
        let order = crate::controls::all_controls(self.app.machine);
        for (control, letter) in order.zip(JUMP.to_uppercase().chars()) {
            if let Some((_, at)) = self.controls.iter().find(|(i, _)| *i == control) {
                self.buf.centered(*at, &format!(" {letter} "), Ink::new(BLACK).on(YELLOW).bold());
            }
        }
    }
}
