use super::{App, Command};
use crate::controls::CONTROLS;

/// Mouse, with positions in cells.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pointer {
    Down,
    Drag,
    Up,
    /// Second button
    Pin,
    /// Up is positive
    Wheel(i32),
}

pub struct Drag {
    control: usize,
    x: u16,
    y: u16,
    value: i32,
    moved: bool,
}

impl App {
    pub fn pointer(&mut self, kind: Pointer, x: u16, y: u16) {
        let hit = self.hits.at(x, y);
        match (kind, hit) {
            (Pointer::Down, Some((_, command))) => {
                self.message.clear();
                self.end_turn();
                self.run(command);
                if let Command::Grab(control) = command {
                    self.drag = Some(Drag { control, x, y, value: self.turned_from(control), moved: false });
                }
            }
            (
                Pointer::Pin,
                Some((_, Command::Grab(control) | Command::Select(control) | Command::Set(control, _))),
            ) => {
                self.run(Command::PinControl(control));
            }
            (Pointer::Drag, _) => {
                let Some(d) = &mut self.drag else { return };
                let k = &CONTROLS[d.control];
                // Up and down for the range, sideways for single steps. The page goes on above and left of the
                // panel, with negative numbers
                let coarse = (d.y as i32 - y as i16 as i32) * (k.max - k.min) / 16;
                let fine = x as i16 as i32 - d.x as i32;
                d.moved |= coarse != 0 || fine != 0;
                let (control, value) = (d.control, d.value + coarse + fine);
                self.set_control(control, value);
                self.settle();
            }
            (Pointer::Up, _) => {
                let clicked = self.drag.take().filter(|d| !d.moved);
                if let (Some(d), Some((area, _))) = (clicked, hit) {
                    let right = x >= area.x + area.width / 2;
                    self.turn(d.control, if right { 5 } else { -5 });
                    self.settle();
                }
            }
            (
                Pointer::Wheel(by),
                Some((_, Command::Grab(control) | Command::Select(control) | Command::Set(control, _))),
            ) => {
                self.select(control);
                self.turn(control, by);
                self.settle();
            }
            (Pointer::Wheel(by), Some((_, Command::PickLink(link)))) => {
                self.run(Command::PickLink(link));
                self.run(Command::ChangeLink(by));
            }
            (Pointer::Wheel(by), Some((_, Command::ChangeLength(_)))) => self.run(Command::ChangeLength(by)),
            _ => {}
        }
    }
}
