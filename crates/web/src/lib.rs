//! Exports for `page/panel.js`. The page draws the cells, plays the samples and sends the keys.
//! Buffers are handed over as pointers into the memory of the module.

use rack::{App, Command, Engine, Key, Msg, Pointer, Position, Song, Sound};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::{Color, Modifier};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

/// Samples between two entries of the position log
const BLOCK: usize = 256;
/// Samples kept if nobody looks, as in a tab in the background
const KEPT: usize = 1 << 16;
/// Below this nothing is heard: 100 dB under full level
const SILENCE: f32 = 1e-5;
/// Seconds of silence after which the page may stop asking for samples
const REST: f64 = 0.25;
const BOLD: u32 = 1 << 24;

struct Player {
    engine: Engine,
    /// What was sent to the speakers and is not heard yet, with the time it ends
    log: VecDeque<(u64, Option<Position>)>,
    unheard: VecDeque<f32>,
    rendered: u64,
    heard: u64,
    /// Samples of silence since the last sound, step or message
    silent: usize,
    /// As many of them make a rest
    rest: usize,
}

impl Player {
    fn render(&mut self, out: &mut [f32]) {
        for block in out.chunks_mut(BLOCK) {
            block.fill_with(|| self.engine.tick());
            self.unheard.extend(block.iter());
            self.rendered += block.len() as u64;
            let e = &self.engine;
            let steps = e.step[0].zip(e.step[1]);
            let position = steps.map(|(bass, drums)| Position {
                step: [bass, drums],
                half_beat: (e.beat * 2.0) as usize,
                pattern: e.pattern,
                queued: e.queued,
                chain_pos: e.chain_pos,
            });
            let still = position.is_none() && block.iter().all(|s| s.abs() < SILENCE);
            self.silent = if still { self.silent + block.len() } else { 0 };
            self.log.push_back((self.rendered, position));
        }
        let extra = self.unheard.len().saturating_sub(KEPT);
        self.unheard.drain(..extra);
        let extra = self.log.len().saturating_sub(KEPT / BLOCK);
        self.log.drain(..extra);
    }
}

struct Speakers(Rc<RefCell<Player>>);

impl Sound for Speakers {
    fn send(&mut self, msg: Msg) -> bool {
        let mut p = self.0.borrow_mut();
        p.engine.handle(msg);
        // Whatever it was, it may be heard
        p.silent = 0;
        true
    }

    fn position(&self) -> Option<Position> {
        let mut p = self.0.borrow_mut();
        let heard = p.heard;
        while p.log.len() > 1 && p.log[0].0 < heard {
            p.log.pop_front();
        }
        p.log.front().and_then(|(_, position)| position.clone())
    }

    fn read(&mut self, into: &mut Vec<f32>) {
        let mut p = self.0.borrow_mut();
        let ahead = (p.rendered - p.heard.min(p.rendered)) as usize;
        let ready = p.unheard.len().saturating_sub(ahead);
        into.extend(p.unheard.drain(..ready));
    }
}

struct Page {
    app: App,
    player: Rc<RefCell<Player>>,
    buffer: Buffer,
    /// Character, foreground with the bold flag, background
    cells: Vec<[u32; 3]>,
    samples: Vec<f32>,
    text: Vec<u8>,
}

thread_local! {
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
}

fn with<T>(f: impl FnOnce(&mut Page) -> T) -> T {
    PAGE.with_borrow_mut(|page| f(page.as_mut().expect("start comes first")))
}

#[unsafe(no_mangle)]
extern "C" fn start(rate: f32, seed: u32) {
    let mut app = App::new(Song::default(), seed);
    let engine = Engine::new(rate as f64, app.song);
    let rest = (rate as f64 * REST) as usize;
    let player = Player {
        engine,
        log: VecDeque::new(),
        unheard: VecDeque::new(),
        rendered: 0,
        heard: 0,
        silent: 0,
        rest,
    };
    let player = Rc::new(RefCell::new(player));
    app.connect(Box::new(Speakers(player.clone())));
    let page = Page { app, player, buffer: Buffer::default(), cells: vec![], samples: vec![], text: vec![] };
    PAGE.set(Some(page));
}

impl Page {
    fn sync(&mut self, ms: f64, heard: f64) {
        self.player.borrow_mut().heard = heard as u64;
        self.app.sync(Duration::from_secs_f64(ms.max(0.0) / 1000.0));
    }
}

/// Tells the program the time, before each key and each move of the pointer. `heard` is as in [`draw`].
#[unsafe(no_mangle)]
extern "C" fn sync(ms: f64, heard: f64) {
    with(|p| p.sync(ms, heard));
}

/// Draws a frame of `width` by `height` cells. `heard` counts the samples that left the speakers.
#[unsafe(no_mangle)]
extern "C" fn draw(width: u16, height: u16, ms: f64, heard: f64) -> *const [u32; 3] {
    with(|p| {
        p.sync(ms, heard);
        p.buffer.resize(Rect::new(0, 0, width, height));
        p.buffer.reset();
        rack::draw(&mut p.app, &mut p.buffer);
        let rgb = |c: Color| match c {
            Color::Rgb(r, g, b) => (r as u32) << 16 | (g as u32) << 8 | b as u32,
            _ => 0,
        };
        p.cells.clear();
        p.cells.extend(p.buffer.content.iter().map(|c| {
            let bold = if c.modifier.contains(Modifier::BOLD) { BOLD } else { 0 };
            [c.symbol().chars().next().map_or(32, u32::from), rgb(c.fg) | bold, rgb(c.bg)]
        }));
        p.cells.as_ptr()
    })
}

#[unsafe(no_mangle)]
extern "C" fn render(count: usize) -> *const f32 {
    with(|p| {
        p.samples.resize(count, 0.0);
        p.player.borrow_mut().render(&mut p.samples);
        p.samples.as_ptr()
    })
}

/// True once the machines are stopped and their sound has died away. Until the next key, click or
/// loaded session no samples are needed.
#[unsafe(no_mangle)]
extern "C" fn quiet() -> bool {
    with(|p| {
        let player = p.player.borrow();
        player.silent >= player.rest
    })
}

/// A character, or one of the numbers the page uses for keys without one.
#[unsafe(no_mangle)]
extern "C" fn key(code: u32) {
    let key = match code {
        1 => Key::Left,
        2 => Key::Right,
        3 => Key::Up,
        4 => Key::Down,
        5 => Key::ShiftLeft,
        6 => Key::ShiftRight,
        7 => Key::ShiftUp,
        8 => Key::ShiftDown,
        9 => Key::Enter,
        10 => Key::Backspace,
        11 => Key::Tab,
        12 => Key::BackTab,
        13 => Key::Esc,
        14..=21 => Key::F(code as u8 - 13),
        22 => Key::Ctrl('z'),
        23 => Key::Ctrl('y'),
        code => match char::from_u32(code) {
            Some(c) => Key::Char(c),
            None => return,
        },
    };
    with(|p| {
        if !p.app.quits(key) {
            p.app.key(key);
        }
    });
}

#[unsafe(no_mangle)]
extern "C" fn pointer(kind: u32, x: u16, y: u16) {
    let kind = match kind {
        0 => Pointer::Down,
        1 => Pointer::Drag,
        2 => Pointer::Up,
        3 => Pointer::Wheel(1),
        5 => Pointer::Pin,
        _ => Pointer::Wheel(-1),
    };
    with(|p| {
        // There is nothing to quit in the browser, as with the key
        let quits = matches!(p.app.hits.at(x, y), Some((_, Command::Press(key))) if p.app.quits(key));
        if !quits {
            p.app.pointer(kind, x, y);
        }
    });
}

#[unsafe(no_mangle)]
extern "C" fn is_running() -> bool {
    with(|p| p.app.playback.running)
}

/// Room for a text of `len` bytes, for [`restore`].
#[unsafe(no_mangle)]
extern "C" fn text(len: usize) -> *mut u8 {
    with(|p| {
        p.text = vec![0; len];
        p.text.as_mut_ptr()
    })
}

/// Loads the session that was written to [`text`]. A broken one is ignored.
#[unsafe(no_mangle)]
extern "C" fn restore() -> bool {
    with(|p| {
        let text = std::mem::take(&mut p.text);
        String::from_utf8(text).is_ok_and(|text| p.app.restore(&text).is_ok())
    })
}

/// Puts the session into [`text`] and returns its length.
#[unsafe(no_mangle)]
extern "C" fn save() -> usize {
    with(|p| {
        p.text = p.app.session().into_bytes();
        p.text.len()
    })
}

/// Puts what the page asks for into [`text`] and returns its length: 0 for the catalog of controls and
/// keys, 1 for the areas on the panel, 2 for the state of the program, 3 for the case the icon of the
/// page wears. That is the name of a light case and nothing for a dark one, which keeps the amber icon.
#[unsafe(no_mangle)]
extern "C" fn tell(what: u32) -> usize {
    with(|p| {
        let text = match what {
            0 => rack::catalog(),
            1 => p.app.spots(),
            3 if p.app.skin.dark_case() => String::new(),
            3 => p.app.skin.case_name().to_string(),
            _ => p.app.state(),
        };
        p.text = text.into_bytes();
        p.text.len()
    })
}

#[unsafe(no_mangle)]
extern "C" fn saved() -> *const u8 {
    with(|p| p.text.as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn begin() {
        start(48000.0, 1);
        draw(80, 24, 0.0, 0.0);
    }

    fn state(name: &str) -> String {
        let all = with(|p| p.app.state());
        let line = all.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix('\t'));
        line.expect("a line with this name").to_string()
    }

    fn told(what: u32) -> String {
        let length = tell(what);
        with(|p| String::from_utf8(p.text[..length].to_vec()).unwrap())
    }

    #[test]
    fn the_icon_wears_a_light_case_and_no_dark_one() {
        begin();
        assert_eq!(told(3), "", "the case at the start is dark");
        key('D' as u32);
        assert_eq!(told(3), "silver");
        // The look turns a light case into a black panel, which is still that case
        key('T' as u32);
        key('j' as u32);
        assert_eq!(told(3), "yellow");
        for _ in 0..4 {
            key('l' as u32);
            assert_eq!(told(3), "yellow");
        }
        key(13);
        assert_eq!(told(3), "silver", "Escape takes the choice back");
        key('D' as u32);
        assert_eq!(told(3), "");
    }

    #[test]
    fn a_key_can_bring_the_time_along() {
        begin();
        key(' ' as u32);
        render(48000);
        // No frame was drawn since the start
        assert_eq!(state("step"), "");
        sync(1000.0, 48000.0);
        // A second at 128 beats a minute
        assert_eq!(state("step"), "8");
    }

    #[test]
    fn it_is_quiet_once_stopped_and_died_away() {
        begin();
        render(24000);
        assert!(quiet());
        key(' ' as u32);
        assert!(!quiet(), "the start");
        render(48000);
        assert!(!quiet(), "running");
        key(' ' as u32);
        render(4800);
        assert!(!quiet(), "the last note still sounds");
        render(96000);
        assert!(quiet());
    }

    #[test]
    fn a_note_by_hand_ends_the_quiet() {
        begin();
        render(24000);
        key('i' as u32);
        assert!(quiet(), "write mode alone makes no sound");
        key('a' as u32);
        assert!(!quiet());
        render(4800);
        assert!(!quiet(), "the note sounds");
        render(96000);
        assert!(quiet());
    }

    #[test]
    fn a_loaded_session_ends_the_quiet() {
        begin();
        render(24000);
        let session = with(|p| p.app.session()).into_bytes();
        text(session.len());
        with(|p| p.text.copy_from_slice(&session));
        assert!(restore());
        draw(80, 24, 30.0, 0.0);
        assert!(!quiet());
    }
}
