//! Reads and translates terminal events.

use rack::{App, Key, Pointer};
use ratatui::crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;
use std::{io, thread};

/// Reads events in a thread of its own. When the terminal is closed, crossterm never returns from
/// reading, and there would be no way left to save.
///
/// The thread only reads while it is asked to, because ratatui reads from the terminal too when its
/// size changes.
pub struct Listener {
    ask: Sender<Duration>,
    answers: Receiver<io::Result<Vec<Event>>>,
    waiting: bool,
}

impl Listener {
    pub fn start() -> Self {
        let (ask, asked) = mpsc::channel();
        let (tell, answers) = mpsc::channel();
        thread::spawn(move || {
            for wait in asked {
                if tell.send(read(wait)).is_err() {
                    break;
                }
            }
        });
        Listener { ask, answers, waiting: false }
    }

    /// Everything that arrived, or nothing after `wait` or a little more.
    pub fn events(&mut self, wait: Duration) -> io::Result<Vec<Event>> {
        if !self.waiting {
            self.waiting = self.ask.send(wait).is_ok();
        }
        match self.answers.recv_timeout(wait + Duration::from_millis(50)) {
            Ok(events) => {
                self.waiting = false;
                events
            }
            Err(RecvTimeoutError::Timeout) => Ok(vec![]),
            Err(e) => Err(io::Error::other(e)),
        }
    }
}

fn read(mut wait: Duration) -> io::Result<Vec<Event>> {
    let mut events = vec![];
    while event::poll(wait)? {
        events.push(event::read()?);
        wait = Duration::ZERO;
    }
    Ok(events)
}

/// True if the session is to be saved now.
pub fn handle(app: &mut App, event: Event) -> bool {
    match event {
        Event::Key(e) if e.kind != KeyEventKind::Release => {
            if e.modifiers.contains(KeyModifiers::ALT) {
                // Option on a Mac. The letter alone would do something nobody asked for, like quit
            } else if e.modifiers.contains(KeyModifiers::CONTROL) {
                match e.code {
                    KeyCode::Char('c') => app.quit = true,
                    KeyCode::Char('s') => return true,
                    KeyCode::Char(c @ ('z' | 'y')) => app.key(Key::Ctrl(c)),
                    _ => {}
                }
            } else if let Some(key) = key(e) {
                app.key(key);
            }
        }
        Event::Mouse(e) => {
            let kind = match e.kind {
                MouseEventKind::Down(MouseButton::Left) => Pointer::Down,
                MouseEventKind::Drag(MouseButton::Left) => Pointer::Drag,
                MouseEventKind::Up(MouseButton::Left) => Pointer::Up,
                MouseEventKind::Down(MouseButton::Right) => Pointer::Pin,
                MouseEventKind::ScrollUp => Pointer::Wheel(1),
                MouseEventKind::ScrollDown => Pointer::Wheel(-1),
                _ => return false,
            };
            app.pointer(kind, e.column, e.row);
        }
        _ => {}
    }
    false
}

fn key(e: KeyEvent) -> Option<Key> {
    let shift = e.modifiers.contains(KeyModifiers::SHIFT);
    Some(match e.code {
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Left if shift => Key::ShiftLeft,
        KeyCode::Right if shift => Key::ShiftRight,
        KeyCode::Up if shift => Key::ShiftUp,
        KeyCode::Down if shift => Key::ShiftDown,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Enter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Tab => Key::Tab,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Esc => Key::Esc,
        KeyCode::F(n) => Key::F(n),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rack::Song;

    #[test]
    fn option_with_a_letter_does_nothing() {
        let mut app = App::new(Song::default(), 1);
        for c in ['q', '5', 'f'] {
            handle(&mut app, Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT)));
        }
        assert!(!app.quit && app.section() == rack::App::new(Song::default(), 1).section());
        assert_eq!(app.context(), rack::App::new(Song::default(), 1).context());
    }

    #[test]
    fn control_s_saves_and_plays_nothing() {
        let mut app = App::new(Song::default(), 1);
        app.key(Key::Char('i'));
        let before = app.song;
        let press = |code, modifiers| Event::Key(KeyEvent::new(code, modifiers));
        assert!(handle(&mut app, press(KeyCode::Char('s'), KeyModifiers::CONTROL)));
        assert_eq!(app.song, before);
        assert!(!handle(&mut app, press(KeyCode::Char('s'), KeyModifiers::NONE)));
        assert!(app.song != before);
        assert!(!handle(&mut app, press(KeyCode::Char('c'), KeyModifiers::CONTROL)));
        assert!(app.quit);
    }
}
