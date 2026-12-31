//! Key bar, help and theme picker. All texts about keys come from the key tables.

use super::Panel;
use super::tracks::note_name;
use crate::app::{Command, Mode};
use crate::controls::*;
use crate::keymap::{ALL, Binding, Context, EVERYWHERE, Key, LIVE, bindings};
use crate::skin::Emblem;
use crate::song::{Gate, Step, VOICES};
use panelkit::layout::{below, center, columns, inset, row};
use panelkit::{Choices, GREY, Ink, Look, Paint, Popup, WHITE};
use ratatui_core::layout::Rect;

/// The entries that fit, each with its place. Three dots at the end if that is not all.
fn key_bar(bindings: &'static [Binding], width: usize) -> (String, Vec<(u16, &'static Binding)>) {
    let shown: Vec<_> = bindings.iter().filter(|b| !b.label.is_empty()).collect();
    let entries: Vec<_> = shown.iter().map(|b| format!("{} {}", b.label, b.does)).collect();
    let len = |n: usize| entries[..n].iter().map(|e| e.chars().count() + 2).sum::<usize>();
    let all = len(entries.len()).saturating_sub(2) <= width;
    let n = if all { entries.len() } else { (0..entries.len()).rev().find(|n| len(*n) < width).unwrap_or(0) };
    let mut bar = entries[..n].join("  ");
    if !all && width > 0 {
        bar += if n > 0 { "  …" } else { "…" };
    }
    (bar, (0..n).map(|i| (len(i) as u16, shown[i])).collect())
}

/// Column of the list of all keys, and the space between two of them
const LIST_WIDTH: u16 = 36;
const LIST_GAP: u16 = 2;

/// A line of the list of all keys. Keys come with the room they get and with what they do
enum Line {
    Blank,
    Title(&'static str),
    Keys(u16, &'static str, &'static str),
}

/// Room for the keys of a table in the list of all keys, so that the texts start in one line.
fn label_width(table: &[Binding]) -> u16 {
    let widths = table.iter().filter_map(Binding::listed).map(|(keys, _)| keys.chars().count() as u16 + 2);
    widths.max().unwrap_or(0)
}

/// Every key table under its title, in columns of `rows` lines.
fn key_columns(rows: usize) -> Vec<Vec<Line>> {
    let mut columns = vec![vec![]];
    for (title, table) in ALL {
        let width = label_width(table);
        let keys = table.iter().filter_map(Binding::listed).map(|(keys, does)| Line::Keys(width, keys, does));
        let group: Vec<_> = std::iter::once(Line::Title(title)).chain(keys).collect();
        let column: &mut Vec<Line> = columns.last_mut().expect("starts with one");
        // A group stays in one piece if a column can hold it
        match column.len() {
            0 => {}
            used if used + 1 + group.len() <= rows => column.push(Line::Blank),
            _ => columns.push(vec![]),
        }
        for line in group {
            if columns.last().is_some_and(|c| c.len() == rows) {
                columns.push(vec![]);
            }
            columns.last_mut().expect("starts with one").push(line);
        }
    }
    columns
}

/// Where the last line of a popup starts with `text`, for the mouse.
fn footer_spot(popup: Rect, text: &str) -> Rect {
    let width = text.chars().count() as u16;
    Rect { x: popup.x + 3, y: popup.bottom().saturating_sub(2), width, height: 1 }
}

/// What is on a step, in words.
fn describe(step: &Step) -> String {
    match step.gate {
        Gate::Rest => return "rest".into(),
        Gate::Tie => return "tie, holds the note before".into(),
        Gate::Note => {}
    }
    let mut text = note_name(step.note).to_string();
    for (on, what) in [
        (step.note == 12, "high"),
        (step.octave > 0, "octave up"),
        (step.octave < 0, "octave down"),
        (step.accent, "accent"),
        (step.slide, "slide"),
    ] {
        if on {
            text += ", ";
            text += what;
        }
    }
    text
}

impl Panel<'_> {
    /// Two lines at the bottom: what is selected and which keys work here.
    pub fn status(&mut self, area: Rect) {
        let [upper, lower] = [row(area, 0), row(area, 1)].map(|r| inset(r, 2, 2));
        let message = self.app.notice();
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
        for (key, text) in [('f', "f jump"), ('T', "T themes"), ('?', "? help")] {
            if let Some(at) = hint.find(text) {
                let width = text.len() as u16;
                self.hits.add(Rect { x: end + at as u16, width, ..lower }, Command::Press(Key::Char(key)));
            }
        }
        if let Some(pinned) = pinned {
            end -= pinned.len() as u16 + if hint.is_empty() { 0 } else { 2 };
            self.buf.text(end, lower.y, &pinned, Ink::new(self.theme.trace()).bold());
        }
        let (bar, entries) = key_bar(bindings(context), end.saturating_sub(lower.x + 2) as usize);
        self.buf.text(lower.x, lower.y, &bar, Ink::new(WHITE));
        for (x, b) in entries {
            self.key_spots(Rect { x: lower.x + x, ..lower }, b, b.label.chars().count() as u16 + 1);
        }
    }

    /// A click on a key does the same as the key. One that is alone with its text takes that along.
    fn key_spots(&mut self, area: Rect, b: &Binding, text: u16) {
        let keys = b.named_keys();
        for (x, width, key) in &keys {
            let width = if keys.len() == 1 { text + b.does.chars().count() as u16 } else { *width };
            self.hits.add(Rect { x: area.x + x, width, height: 1, ..area }, Command::Press(*key));
        }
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
            let note = describe(&app.song.bass[app.decks[Machine::Bass as usize].pattern][step]);
            let locks = if list.is_empty() { String::new() } else { format!("  Locks {}", list.join(", ")) };
            return Some((format!("STEP {}", step + 1), note + &locks));
        }
        if app.context() == Context::Patterns {
            let deck = app.deck();
            let empty = match app.machine {
                Machine::Bass => app.song.bass[deck.slot].iter().all(|s| s.gate == Gate::Rest),
                Machine::Drums => app.song.drums[deck.slot].iter().all(|row| *row == 0),
            };
            let states = [
                (app.playback.running && app.sounding(app.machine) == deck.slot, "plays"),
                (deck.queued == Some(deck.slot), "comes next"),
                (deck.pattern == deck.slot, "in view"),
                (empty, "empty"),
            ];
            let states: Vec<_> = states.into_iter().filter(|(is, _)| *is).map(|(_, text)| text).collect();
            let info = match (states.is_empty(), app.playback.running) {
                (false, _) => states.join(", "),
                (_, false) => "Enter loads it".into(),
                (_, true) if app.song.in_track_mode(app.machine) => "The track picks the pattern now".into(),
                (_, true) => "Enter plays it next".into(),
            };
            return Some((format!("PATTERN {}", deck.slot + 1), info));
        }
        if app.context() == Context::Track {
            let (deck, chain) = (app.deck(), app.song.chains[app.machine as usize]);
            let on = app.song.in_track_mode(app.machine);
            let info = format!(
                "plays pattern {}. Track mode is {}",
                chain.slots[deck.link] + 1,
                if on { "on" } else { "off" }
            );
            return Some((format!("SLOT {} of {}", deck.link + 1, chain.len), info));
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
        let info = match i {
            DIST_DRIVE | DIST_TONE | DIST_LEVEL if app.song.knobs[DISTORTION] == 0 => {
                "Does nothing while DISTORTION is off"
            }
            SWEEP_SPEED if app.song.knobs[ACCENT_SWEEP] == 0 => "Does nothing while ACC SWEEP is 0",
            _ => k.info,
        };
        Some((format!("{} {}", k.name, k.show(app.song.knobs[i])), info.to_string()))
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
        let Mode::Help { writing, page } = self.app.mode else { return };
        if page > 0 {
            return self.all_keys(area, page - 1);
        }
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
        let place = center(area, 76, height + 5);
        let more = "? all keys";
        let footer = format!("{more}. Any other key closes this. A click on a key presses it.");
        let inner = self.popup(place, title, &footer);
        self.hits.add(footer_spot(place, more), Command::OpenHelp);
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

    /// The list of all keys. What does not fit is on further pages, and a page that is not there
    /// counts from the first one again.
    fn all_keys(&mut self, area: Rect, page: usize) {
        let columns = key_columns(area.height.saturating_sub(5).max(1) as usize);
        let stride = LIST_WIDTH + LIST_GAP;
        let fit = ((area.width.saturating_sub(6) + LIST_GAP) / stride).max(1) as usize;
        let pages = columns.len().div_ceil(fit);
        let page = page % pages;
        let shown = fit.min(columns.len()) as u16;
        let tallest = columns.iter().map(Vec::len).max().unwrap_or(0) as u16;
        let (title, footer) = if pages > 1 {
            let footer = "? or ↓ next page, ↑ back. Any other key closes this.";
            (format!("ALL KEYS {}/{pages}", page + 1), footer)
        } else {
            ("ALL KEYS".into(), "Any key but ? and the arrows closes this.")
        };
        let place = center(area, shown * stride - LIST_GAP + 6, tallest + 5);
        let inner = self.popup(place, &title, footer);
        if pages > 1 {
            self.hits.add(footer_spot(place, "? or ↓ next page"), Command::OpenHelp);
        }
        let on_page = columns.iter().skip(page * fit).take(fit);
        for (column, x) in on_page.zip((inner.x..).step_by(stride as usize)) {
            for (line, y) in column.iter().zip(inner.y..) {
                match *line {
                    Line::Blank => {}
                    Line::Title(title) => self.buf.text(x, y, title, Ink::new(GREY).bold()),
                    Line::Keys(width, keys, does) => {
                        self.buf.text(x, y, keys, Ink::new(self.theme.trace()).bold());
                        self.buf.text(x + width, y, does, Ink::new(WHITE));
                    }
                }
            }
        }
    }

    fn key_list(&mut self, area: Rect, bindings: &[Binding], width: u16) -> u16 {
        let mut used = 0;
        for (b, line) in bindings.iter().filter(|b| !b.label.is_empty()).zip(area.rows()) {
            self.buf.text(line.x, line.y, b.label, Ink::new(self.theme.trace()).bold());
            self.buf.text(line.x + width, line.y, b.does, Ink::new(WHITE));
            self.key_spots(line, b, width);
            used += 1;
        }
        used
    }

    /// Changes show at once on the panel behind it.
    pub fn themes(&mut self, area: Rect) {
        let skin = &self.app.skin;
        let cases = skin.cases();
        let height = cases.len().max(Look::ALL.len()) as u16 + 7;
        let (bar, _) = key_bar(bindings(Context::Themes), 60);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_of_the_list_of_all_keys_fits_its_column() {
        for (title, table) in ALL {
            assert!(title.len() <= LIST_WIDTH as usize, "{title}");
            for (keys, does) in table.iter().filter_map(Binding::listed) {
                let width = label_width(table) as usize + does.chars().count();
                assert!(width <= LIST_WIDTH as usize, "{keys} {does} in {title}");
            }
        }
    }
}
