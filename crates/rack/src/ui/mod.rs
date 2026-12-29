//! Front panels of both machines, from the full screen down to 80x24.

mod background;
mod bassline;
mod compact;
mod controls;
mod display;
mod drumkit;
mod emblem;
mod overlay;
mod tracks;

use crate::app::{App, Command, Mode};
use crate::controls::{Machine, Section};
use panelkit::layout::{below, row};
use panelkit::{BLACK, Edge, HitMap, Ink, Led, Paint, Strip, Tag, Theme, WHITE};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::widgets::Widget;

const PANEL: (u16, u16) = (112, 34);
const COMPACT: (u16, u16) = (80, 24);
/// Width of the machine in the background, and the screen width from which it gets more
const BACKGROUND: u16 = 23;
const WIDE_BACKGROUND: u16 = 39;
const WIDE_SCREEN: u16 = 176;
const STATUS: u16 = 2;

/// Everything a view needs while it draws.
struct Panel<'a> {
    app: &'a App,
    theme: Theme,
    buf: &'a mut Buffer,
    hits: &'a mut HitMap<Command>,
    /// Where the controls were drawn, for the jump letters
    controls: Vec<(usize, Rect)>,
}

/// Fills the buffer and remembers which areas react to the mouse.
pub fn draw(app: &mut App, buf: &mut Buffer) {
    let mut hits = HitMap::default();
    let theme = app.skin.theme();
    Panel { app, theme, buf, hits: &mut hits, controls: vec![] }.screen();
    app.hits = hits;
}

impl Panel<'_> {
    fn screen(&mut self) {
        let screen = self.buf.area;
        self.buf.wash(screen, BLACK);
        let fits = |(w, h): (u16, u16)| screen.width >= w && screen.height >= h;
        if !fits(COMPACT) {
            let (w, h) = COMPACT;
            let text = format!("needs {w}x{h} characters, this is {}x{}", screen.width, screen.height);
            self.buf.text(screen.x, screen.y, &text, Ink::new(WHITE));
            return;
        }
        let panels = Rect { height: screen.height - STATUS, ..screen };
        if fits(PANEL) {
            let front = self.background(panels);
            match self.app.machine {
                Machine::Bass => self.bassline(front),
                Machine::Drums => self.drumkit(front),
            }
            self.mute_sign(front);
            if front.width == panels.width {
                // Only one machine fits, so the other one gets a line in a free spot
                let (x, up) = if self.app.machine == Machine::Bass { (2, 2) } else { (front.width - 12, 1) };
                self.background_line(Rect::new(x, front.bottom() - up, front.width - x - 1, 1));
            }
        } else {
            self.compact(panels);
        }
        if self.app.mode == Mode::Jump {
            self.jump_letters();
        }
        self.status(below(screen, panels.height));
        match self.app.mode {
            Mode::Help => self.help(panels),
            Mode::Themes(_) => self.themes(panels),
            _ => {}
        }
    }

    /// Draws the other machine if there is room and returns what is left for the one in front.
    /// The bassline stays on the left and the drums on the right.
    fn background(&mut self, area: Rect) -> Rect {
        if area.width < PANEL.0 + 1 + BACKGROUND {
            return area;
        }
        let width = if area.width >= WIDE_SCREEN { WIDE_BACKGROUND } else { BACKGROUND };
        let mut front = Rect { width: area.width - width - 1, ..area };
        let mut back = Rect { x: front.right() + 1, width, ..area };
        if self.app.machine == Machine::Drums {
            back.x = area.x;
            front.x = back.right() + 1;
        }
        // First, so the parts of the view that do more win
        self.hits.add(back, Command::Swap);
        self.background_machine(back, self.app.machine.other());
        front
    }

    fn mute_sign(&mut self, area: Rect) {
        if self.app.song.machine_muted[self.app.machine as usize] {
            let ink = Ink::new(WHITE).on(self.theme.accent).bold();
            self.buf.text(area.right().saturating_sub(8), area.y, " MUTE ", ink);
        }
    }

    // Small parts used by all views

    fn put(&mut self, widget: impl Widget, area: Rect) {
        widget.render(area, self.buf);
    }

    fn strip(&mut self, area: Rect) {
        Strip(&self.theme).render(area, self.buf);
    }

    fn edge(&mut self, area: Rect) {
        Edge(&self.theme).render(area, self.buf);
    }

    fn led(&mut self, x: u16, y: u16, on: bool) {
        Led(&self.theme, on).render(Rect::new(x, y, 1, 1), self.buf);
    }

    fn tag(&mut self, area: Rect, section: Section) {
        let machine = self.app.machine;
        let name = section.name(machine);
        let tag = Tag::new(&self.theme, section.digit(), name);
        tag.selected(self.app.is_focused(machine, section)).render(area, self.buf);
        let width = Tag::width(name).min(area.width);
        self.hits.add(Rect { width, ..row(area, 0) }, Command::Section(section as usize));
    }

    /// Colours of something under the cursor. Without the focus the cursor stays visible.
    fn cursor(&self, here: bool, focused: bool, plain: Ink) -> Ink {
        match (here, focused) {
            (true, true) => Ink::new(WHITE).on(self.theme.accent).bold(),
            (true, false) => Ink::new(self.theme.hi).on(self.theme.ink).bold(),
            _ => plain,
        }
    }
}
