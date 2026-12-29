//! Translates terminal events.

use rack::{App, Key, Pointer};
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};

pub fn handle(app: &mut App, event: Event) {
    match event {
        Event::Key(e) if e.kind != KeyEventKind::Release => {
            if e.modifiers.contains(KeyModifiers::CONTROL) {
                app.quit |= e.code == KeyCode::Char('c');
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
                _ => return,
            };
            app.pointer(kind, e.column, e.row);
        }
        _ => {}
    }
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
