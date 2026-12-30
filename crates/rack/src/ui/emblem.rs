use super::Panel;
use crate::controls::Machine;
use crate::skin::Emblem;
use panelkit::Sprite;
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

const EVIL: [&str; 15] = [
    "......########......",
    "....###......###....",
    "...##..........##...",
    "..##............##..",
    ".##.##........##.##.",
    ".#...###....###...#.",
    "##....###..###....##",
    "##.....##..##.....##",
    "##................##",
    ".#.#............#.#.",
    ".##.############.##.",
    "..##.##.####.##.##..",
    "...##.#..##..#.##...",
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

impl Panel<'_> {
    pub fn emblem(&mut self, area: Rect, machine: Machine) {
        let theme = self.theme;
        let (rows, face) = match (machine, self.app.skin.emblem()) {
            (Machine::Drums, _) => (&DRUMS, false),
            (_, Emblem::Name) => (&BASSLINE, false),
            (_, Emblem::Smiley) => (&SMILEY, true),
            (_, Emblem::Evil) => (&EVIL, true),
        };
        let lit = machine == Machine::Drums && self.app.kicks();
        let (ink, mark) = if lit { (theme.led, theme.ink) } else { (theme.ink, theme.accent) };
        self.put(Sprite::new(&theme, rows).filled(face).ink(ink).mark(mark), area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_equally_long() {
        for picture in [SMILEY, EVIL, BASSLINE, DRUMS] {
            assert!(picture.iter().all(|row| row.len() == 20));
        }
    }
}
