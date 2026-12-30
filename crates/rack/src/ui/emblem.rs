use super::Panel;
use crate::controls::Machine;
use crate::skin::Emblem;
use panelkit::Sprite;
use panelkit::layout::{below, center};
use ratatui_core::layout::Rect;

const SMILEY: [&str; 15] = [
    "......########......",
    "....###......###....",
    "...##..........##...",
    "..##............##..",
    ".##....##..##....##.",
    ".#.....##..##.....#.",
    "##.....##..##.....##",
    "##.....##..##.....##",
    "##................##",
    ".#..##........##..#.",
    ".##..##......##..##.",
    "..##..########..##..",
    "...##..........##...",
    "....###......###....",
    "......########......",
];

/// With the fangs of the face on the tutorial page
const EVIL: [&str; 15] = [
    "......########......",
    "....###......###....",
    "...##..........##...",
    "..##............##..",
    ".##.##........##.##.",
    ".#...###....###...#.",
    "##....###..###....##",
    "##.....##..##.....##",
    "##.#............#.##",
    ".#.##############.#.",
    ".##.##.##..##.##.##.",
    "..##.###....###.##..",
    "...##..........##...",
    "....###......###....",
    "......########......",
];

/// The number of the machine and its signal: a wave
const BASSLINE: [&str; 15] = [
    "###########....o....",
    "############....oo..",
    "############......oo",
    "........####...ooooo",
    "........####...o....",
    "........####....oo..",
    "..##########......oo",
    "..#########....ooooo",
    "..##########...o....",
    "........####....oo..",
    "........####......oo",
    "........####...ooooo",
    "############...o....",
    "############....oo..",
    "###########.......oo",
];

/// Four on the floor
const DRUMS: [&str; 15] = [
    ".##########....ooooo",
    "############...ooooo",
    "############...ooooo",
    "####................",
    "####...........ooooo",
    "####...........ooooo",
    "###########....ooooo",
    "############........",
    "############...ooooo",
    "####....####...ooooo",
    "####....####...ooooo",
    "####....####........",
    "############...ooooo",
    "############...ooooo",
    ".##########....ooooo",
];

/// Columns for the emblem between the knobs. The machine in the background keeps to it as well
const WIDTH: u16 = 12;

impl Panel<'_> {
    /// Goes into the upper strip of a machine, so both stand on the same line and are equally large.
    pub fn emblem(&mut self, strip: Rect, machine: Machine) {
        let theme = self.theme;
        let (rows, face) = match (machine, self.app.skin.emblem()) {
            (Machine::Drums, _) => (&DRUMS, false),
            (_, Emblem::Name) => (&BASSLINE, false),
            (_, Emblem::Smiley) => (&SMILEY, true),
            (_, Emblem::Evil) => (&EVIL, true),
        };
        let lit = machine == Machine::Drums && self.app.kicks();
        let (ink, mark) = if lit { (theme.led, theme.ink) } else { (theme.ink, theme.accent) };
        self.put(
            Sprite::new(&theme, rows).filled(face).ink(ink).mark(mark),
            center(below(strip, 1), WIDTH, strip.height),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{App, Command};
    use ratatui_core::{buffer::Buffer, style::Color};
    use std::ops::Range;

    #[test]
    fn rows_are_equally_long() {
        for picture in [SMILEY, EVIL, BASSLINE, DRUMS] {
            assert!(picture.iter().all(|row| row.len() == 20));
        }
    }

    /// Rows of the upper strip with a bar of ink at least four cells wide. Only the numbers have those
    fn bars(screen: &Buffer, ink: Color, columns: Range<u16>) -> Vec<u16> {
        let solid = |x: u16, y: u16| screen[(x, y)].fg == ink && screen[(x, y)].bg == ink;
        (1..12)
            .filter(|y| columns.clone().any(|x| (x..x + 4).all(|x| x < columns.end && solid(x, *y))))
            .collect()
    }

    #[test]
    fn both_numbers_stand_on_the_same_line() {
        for (width, height) in [(136, 36), (136, 41), (186, 50), (240, 40), (300, 90)] {
            for machine in Machine::ALL {
                let mut app = App::new(Default::default(), 7);
                app.skin.pick_emblem(Emblem::Name);
                app.run(Command::Front(machine));
                let mut screen = Buffer::empty(Rect::new(0, 0, width, height));
                crate::ui::draw(&mut app, &mut screen);
                let back = if width < 176 { 23 } else { 39 };
                let split = if machine == Machine::Bass { width - back - 1 } else { back };
                let ink = app.skin.theme().ink.into();
                let three = bars(&screen, ink, 0..split);
                assert_eq!(three.len(), 3, "{width}x{height}: {three:?}");
                assert_eq!(
                    three,
                    bars(&screen, ink, split..width),
                    "{width}x{height}, {} in front",
                    machine.name()
                );
            }
        }
    }
}
