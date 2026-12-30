//! Key bar, help and theme picker. All texts about keys come from the key tables.

use super::Panel;
use crate::app::{Command, Mode};
use crate::controls::{CONTROLS, Machine};
use crate::keymap::{Binding, Context, EVERYWHERE, LIVE, bindings};
use crate::skin::Emblem;
use crate::song::VOICES;
use panelkit::layout::{below, center, columns, inset, row};
use panelkit::{Choices, GREY, Ink, Look, Paint, Popup, WHITE};
use ratatui_core::layout::Rect;

fn key_bar(bindings: &[Binding], width: usize) -> String {
    let mut bar = String::new();
    for b in bindings.iter().filter(|b| !b.label.is_empty()) {
        let entry = format!("{}{} {}", if bar.is_empty() { "" } else { "  " }, b.label, b.does);
        if bar.chars().count() + entry.chars().count() > width {
            break;
        }
        bar += &entry;
    }
    bar
}

impl Panel<'_> {
    /// Two lines at the bottom: what is selected and which keys work here.
    pub fn status(&mut self, area: Rect) {
        let [upper, lower] = [row(area, 0), row(area, 1)].map(|r| inset(r, 2, 2));
        let message = &self.app.message;
        let sign = self.held_sign(upper);
        let upper = inset(upper, sign, 0);
        let end = match self.selection() {
            Some((title, info)) => {
                self.buf.text(upper.x, upper.y, &title, Ink::new(self.theme.trace()).bold());
                let x = upper.x + title.len() as u16 + 2;
                self.buf.text(x, upper.y, &info, Ink::new(WHITE));
                x + info.chars().count() as u16 + 2
            }
            None => upper.x,
        };
        let len = message.chars().count() as u16;
        // On small screens a message is worth more than the description
        let x = upper.right().saturating_sub(len).max(upper.x);
        if !message.is_empty() {
            let from = if x < end { x.saturating_sub(2).max(upper.x) } else { x };
            self.buf.wash(Rect { x: from, width: area.right() - from, ..upper }, panelkit::BLACK);
            self.buf.text(x, upper.y, message, Ink::new(GREY));
        }

        let context = self.app.context();
        let hint = match context {
            Context::Mute
            | Context::Piano
            | Context::Pads
            | Context::Jump
            | Context::Themes
            | Context::Help => "",
            _ if area.width < super::PANEL.0 => "? help",
            _ => "f jump  T themes  ? help",
        };
        let pinned = self.app.pinned.map(|i| {
            let k = &CONTROLS[i];
            format!("[ ] {} {}", k.name, k.show(self.app.song.knobs[i]))
        });
        if matches!(context, Context::Themes | Context::Help) {
            return;
        }
        let mut end = lower.right() - hint.len() as u16;
        self.buf.text(end, lower.y, hint, Ink::new(GREY));
        if let Some(pinned) = pinned {
            end -= pinned.len() as u16 + if hint.is_empty() { 0 } else { 2 };
            self.buf.text(end, lower.y, &pinned, Ink::new(self.theme.trace()).bold());
        }
        let bar = key_bar(bindings(context), end.saturating_sub(lower.x + 2) as usize);
        self.buf.text(lower.x, lower.y, &bar, Ink::new(WHITE));
    }

    /// Says which pattern is in view and which one plays, as long as the view does not follow.
    fn held_sign(&mut self, area: Rect) -> u16 {
        let app = self.app;
        let deck = app.deck();
        if !deck.held {
            return 0;
        }
        let text = format!(" SHOWS {}  PLAYS {} ", deck.pattern + 1, app.sounding(app.machine) + 1);
        let width = text.len() as u16;
        self.buf.text(area.x, area.y, &text, Ink::new(WHITE).on(self.theme.accent).bold());
        self.hits.add(Rect { width, ..area }, Command::ToggleFollow);
        width + 2
    }

    fn selection(&self) -> Option<(String, String)> {
        let app = self.app;
        if app.context() == Context::DrumSteps {
            let deck = app.decks[Machine::Drums as usize];
            let on = app.song.drums[deck.pattern][app.voice] >> deck.step & 1 == 1;
            let muted = if app.song.voice_muted[app.voice] { ", voice muted" } else { "" };
            let state = format!("{}{muted}", if on { "on" } else { "off" });
            return Some((format!("{} {}", VOICES[app.voice].1, deck.step + 1), state));
        }
        if app.context() == Context::BassSteps {
            let step = app.decks[Machine::Bass as usize].step;
            let locks = app.locks(step);
            let list: Vec<_> =
                locks.iter().map(|(i, v)| format!("{} {}", CONTROLS[i].name, CONTROLS[i].show(v))).collect();
            let info = if list.is_empty() { "no locks".into() } else { format!("locks {}", list.join(", ")) };
            return Some((format!("STEP {}", step + 1), info));
        }
        if app.context() == Context::Piano {
            let k = &CONTROLS[app.lock_knob];
            let to = if app.plays_along(Machine::Bass) { "the step that plays" } else { "the cursor" };
            return Some((
                format!("{} {}", k.name, k.show(app.knob(app.lock_knob))),
                format!("letters and ↑↓ write to {to}"),
            ));
        }
        let i = app.selected_control().filter(|_| app.mode == Mode::Normal)?;
        let k = &CONTROLS[i];
        Some((format!("{} {}", k.name, k.show(app.song.knobs[i])), k.info.to_string()))
    }

    fn popup(&mut self, area: Rect, title: &str, footer: &str) -> Rect {
        let theme = self.theme;
        self.put(Popup { theme: &theme, title, footer }, area);
        self.hits.cover(self.buf.area, Command::Close);
        Popup::inner(area)
    }

    /// Keys of the panel or of the letters on the left, keys of the section on the right. The live
    /// keys follow where there is room.
    pub fn help(&mut self, area: Rect) {
        let writing = self.app.mode == Mode::Help { writing: true };
        let bass = self.app.machine == Machine::Bass;
        let (first, second) = match (writing, bass) {
            (true, true) => (bindings(Context::Piano), &[][..]),
            (true, false) => (bindings(Context::Pads), &[][..]),
            (false, _) => (EVERYWHERE, bindings(self.app.section_context())),
        };
        let notes: &[&str] = match (writing, bass) {
            (true, true) => &[
                "a s d f g h j k are the white keys,",
                "w e t y u the black ones above them.",
                "While a pattern runs, notes land on",
                "the step that plays. F holds the view",
                "and writes at the cursor instead.",
            ],
            (true, false) => &["While a pattern runs, hits land on", "the step that plays."],
            _ => &["h j k l work like the arrows.", "The mouse drags knobs, the right", "button pins them."],
        };
        let lines = |list: &[Binding]| list.iter().filter(|b| !b.label.is_empty()).count() as u16;
        let gap = |list: &[Binding]| !list.is_empty() as u16;
        let right_side = lines(second) + gap(second) + lines(LIVE);
        let left_side = lines(first) + if writing { notes.len() as u16 + 1 } else { 0 };
        let height = left_side.max(right_side + if writing { 0 } else { notes.len() as u16 + 1 });
        let title = if writing { "HELP, LETTER KEYS" } else { "HELP" };
        let inner = self.popup(center(area, 76, height + 5), title, "Any key closes this.");
        let [left, right] = columns(inner, [(37, 1), (34, 1)]);

        let used = self.key_list(left, first, if writing { 11 } else { 8 });
        let under_left = below(left, used);
        let used = self.key_list(right, second, 11);
        let spare = right_side <= right.height;
        let rest = below(right, used + if spare { gap(second) } else { 0 });
        let fit = LIVE.len().min(rest.height as usize);
        let used = self.key_list(rest, &LIVE[..fit], 9);
        self.key_list(under_left, &LIVE[fit..], 8);

        let place = if writing { under_left } else { below(rest, used) };
        if place.height <= notes.len() as u16 {
            return;
        }
        for (i, line) in notes.iter().enumerate() {
            let y = place.bottom() - (notes.len() - i) as u16;
            self.buf.text(place.x, y, line, Ink::new(GREY));
        }
    }

    fn key_list(&mut self, area: Rect, bindings: &[Binding], width: u16) -> u16 {
        let mut used = 0;
        for (b, line) in bindings.iter().filter(|b| !b.label.is_empty()).zip(area.rows()) {
            self.buf.text(line.x, line.y, b.label, Ink::new(self.theme.trace()).bold());
            self.buf.text(line.x + width, line.y, b.does, Ink::new(WHITE));
            used += 1;
        }
        used
    }

    /// Changes show at once on the panel behind it.
    pub fn themes(&mut self, area: Rect) {
        let skin = &self.app.skin;
        let cases = skin.cases();
        let height = cases.len().max(Look::ALL.len()) as u16 + 7;
        let bar = key_bar(bindings(Context::Themes), 60);
        let width = (bar.chars().count() as u16 + 6).min(area.width);
        // Leaves the knobs in sight
        let y = area.bottom().saturating_sub(height + 1);
        let place = Rect { y, height, ..center(area, width, height) };
        let inner = self.popup(place, "THEMES", &bar);

        let theme = self.theme;
        let looks = Look::ALL.map(Look::name);
        let emblems = Emblem::ALL.map(Emblem::name);
        let [case, look, emblem] = columns(inner, [(16, 1), (14, 1), (12, 1)]);
        let lists = [
            (case, "CASE", &cases[..], skin.choice.case),
            (look, "LOOK", &looks[..], skin.choice.look as usize),
            (emblem, "EMBLEM", &emblems[..], skin.emblem() as usize),
        ];
        self.hits.add(place, Command::Stay);
        for (column, title, names, at) in lists {
            self.put(Choices { theme: &theme, title, names, at }, column);
            for i in 0..names.len() {
                let command = match title {
                    "CASE" => Command::PickCase(i),
                    "LOOK" => Command::PickLook(i),
                    _ if i == at => continue,
                    _ => Command::PickEmblem(i),
                };
                self.hits.add(Choices::line(column, i), command);
            }
        }
    }
}
