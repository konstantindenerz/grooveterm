//! Which key does what. The key bar and the help are generated from the same tables.

use crate::app::Command::{self, *};
use crate::controls::{Machine, TEMPO};
use crate::song::Gate;
use Key::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Char(char),
    Left,
    Right,
    Up,
    Down,
    ShiftLeft,
    ShiftRight,
    ShiftUp,
    ShiftDown,
    Enter,
    Backspace,
    Tab,
    BackTab,
    Esc,
    F(u8),
    Ctrl(char),
}

/// What the keys apply to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Context {
    Knobs,
    Switches,
    BassSteps,
    DrumSteps,
    Patterns,
    Track,
    /// Letters play notes
    Piano,
    /// Letters play drums
    Pads,
    /// The next letter mutes a drum
    Mute,
    Jump,
    Themes,
    Help,
}

pub struct Binding {
    /// Empty for keys that the key bar leaves out
    pub label: &'static str,
    pub does: &'static str,
    /// Keys and text for the list of all keys. Empty for keys that need no mention
    listed: (&'static str, &'static str),
    keys: &'static [(Key, Command)],
}

impl Binding {
    /// Keys and text for the list of all keys, which also has the keys without a place in the key bar.
    pub fn listed(&self) -> Option<(&'static str, &'static str)> {
        Some(self.listed).filter(|(keys, _)| !keys.is_empty())
    }

    /// The keys named in the label with their place in it, for the mouse. Ranges like 1-9 have none.
    pub fn named_keys(&self) -> Vec<(u16, u16, Key)> {
        let mut found = vec![];
        let mut x = 0;
        for word in self.listed.0.split(' ') {
            let len = word.chars().count() as u16;
            let (shift, arrows) = match word.strip_prefix("Shift+") {
                Some(rest) => (6, rest),
                None => (0, word),
            };
            if arrows.chars().all(|c| "←→↑↓".contains(c)) {
                for (i, c) in arrows.chars().enumerate() {
                    let key = match (c, shift > 0) {
                        ('←', false) => Left,
                        ('←', true) => ShiftLeft,
                        ('→', false) => Right,
                        ('→', true) => ShiftRight,
                        ('↑', false) => Up,
                        ('↑', true) => ShiftUp,
                        (_, false) => Down,
                        (_, true) => ShiftDown,
                    };
                    found.push((x + shift + i as u16, 1, key));
                }
            } else {
                let mut chars = word.chars();
                let key = match (word, chars.next(), chars.next()) {
                    ("Enter", ..) => Enter,
                    ("Backspace", ..) => Backspace,
                    ("Tab", ..) => Tab,
                    ("Esc", ..) => Esc,
                    ("Space", ..) => Char(' '),
                    ("Ctrl+Z", ..) => Ctrl('z'),
                    // A comma behind a key only separates it from the next one
                    (_, Some(c), None | Some(',')) => Char(c),
                    _ => Esc,
                };
                found.push((x, len, key));
            }
            x += len + 1;
        }
        found.retain(|(.., key)| self.keys.iter().any(|(k, _)| k == key));
        found
    }
}

const fn bind(label: &'static str, does: &'static str, keys: &'static [(Key, Command)]) -> Binding {
    Binding { label, does, listed: (label, does), keys }
}

/// Keys that work without a place in the key bar. Only the list of all keys names them.
const fn quiet(label: &'static str, does: &'static str, keys: &'static [(Key, Command)]) -> Binding {
    Binding { label: "", does: "", listed: (label, does), keys }
}

pub const PIANO: &str = "awsedftgyhujk";
pub const PADS: &str = "asdfghjk";
/// Letters shown on the controls in jump mode
pub const JUMP: &str = "abcdefghijklmnopqrstuvwxyz";

pub static EVERYWHERE: &[Binding] = &[
    bind("0", "other machine", &[(Char('0'), Swap)]),
    bind(
        "H L",
        "left, right machine",
        &[
            (Char('H'), Front(Machine::Bass)),
            (Char('L'), Front(Machine::Drums)),
            (ShiftLeft, Front(Machine::Bass)),
            (ShiftRight, Front(Machine::Drums)),
        ],
    ),
    bind("M", "mute other machine", &[(Char('M'), MuteOther)]),
    bind(
        "1-9",
        "section",
        &[
            (Char('1'), Section(0)),
            (Char('2'), Section(1)),
            (Char('3'), Section(2)),
            (Char('4'), Section(3)),
            (Char('5'), Section(4)),
            (Char('6'), Section(5)),
            (Char('7'), Section(6)),
            (Char('8'), Section(7)),
            (Char('9'), Section(8)),
        ],
    ),
    bind("Tab", "next section", &[(Tab, NextSection(1)), (BackTab, NextSection(8))]),
    bind("f", "jump to any control", &[(Char('f'), OpenJump)]),
    bind("Space", "run, stop", &[(Char(' '), RunStop)]),
    bind(
        "+ -",
        "tempo",
        &[(Char('+'), Nudge(TEMPO, 1)), (Char('='), Nudge(TEMPO, 1)), (Char('-'), Nudge(TEMPO, -1))],
    ),
    bind("i", "play with letter keys", &[(Char('i'), StartWriting)]),
    bind("z Z", "undo, redo", &[(Char('z'), Undo), (Char('Z'), Redo)]),
    quiet("Ctrl+Z", "undo, Ctrl+Y redo", &[(Ctrl('z'), Undo), (Ctrl('y'), Redo)]),
    bind("A", "accent all notes", &[(Char('A'), AccentAll)]),
    bind("T", "themes", &[(Char('T'), OpenThemes)]),
    bind("D", "dark mode", &[(Char('D'), DarkMode)]),
    bind("?", "help", &[(Char('?'), OpenHelp)]),
    bind("q", "quit and save, Ctrl+S saves", &[(Char('q'), Quit)]),
];

/// Also work while the letters play, so a hand on them never has to leave a mode first.
pub static LIVE: &[Binding] = &[
    bind(
        "F1-F8",
        "mute drum, BD to CH",
        &[
            (F(1), Mute(1)),
            (F(2), Mute(2)),
            (F(3), Mute(3)),
            (F(4), Mute(4)),
            (F(5), Mute(5)),
            (F(6), Mute(6)),
            (F(7), Mute(7)),
            (F(8), Mute(8)),
        ],
    ),
    bind(", a-k", "the same with pad letters", &[(Char(','), StartMute)]),
    // On German keyboards the brackets need three fingers
    bind(
        "[ ] ö ä",
        "turn the pinned knob",
        &[
            (Char('['), TurnPinned(-1)),
            (Char(']'), TurnPinned(1)),
            (Char('ö'), TurnPinned(-1)),
            (Char('ä'), TurnPinned(1)),
        ],
    ),
    bind(
        "{ } Ö Ä",
        "by 10",
        &[
            (Char('{'), TurnPinned(-10)),
            (Char('}'), TurnPinned(10)),
            (Char('Ö'), TurnPinned(-10)),
            (Char('Ä'), TurnPinned(10)),
        ],
    ),
    bind("P", "pin or unpin this knob", &[(Char('P'), Pin)]),
    bind("< >", "pattern of other machine", &[(Char('<'), QueueOther(-1)), (Char('>'), QueueOther(1))]),
    bind("F", "follow or hold the pattern", &[(Char('F'), ToggleFollow)]),
    bind("R", "realign both machines", &[(Char('R'), Realign)]),
];

static MUTE_KEYS: &[Binding] = &[
    bind("a s d f", "BD SD LT HT", &[]),
    bind("g h j k", "CY CP OH CH mute or back in", &[]),
    bind("Esc", "cancel", &[(Esc, Close)]),
];

static KNOBS: &[Binding] = &[
    bind("←→", "control", &[(Left, Walk(-1)), (Right, Walk(1)), (Char('h'), Walk(-1)), (Char('l'), Walk(1))]),
    bind("↑↓", "turn", &[(Up, Turn(1)), (Down, Turn(-1)), (Char('k'), Turn(1)), (Char('j'), Turn(-1))]),
    bind(
        "Shift+↑↓",
        "by 10",
        &[(ShiftUp, Turn(10)), (ShiftDown, Turn(-10)), (Char('K'), Turn(10)), (Char('J'), Turn(-10))],
    ),
    bind("Backspace", "reset", &[(Backspace, Reset)]),
];

/// The arrows do the same as on a knob
static SWITCHES: &[Binding] = &[
    bind("←→", "control", &[(Left, Walk(-1)), (Right, Walk(1)), (Char('h'), Walk(-1)), (Char('l'), Walk(1))]),
    bind("↑↓", "position", &[(Up, Turn(1)), (Down, Turn(-1)), (Char('k'), Turn(1)), (Char('j'), Turn(-1))]),
    bind("Enter", "next position", &[(Enter, Cycle)]),
    bind("Backspace", "reset", &[(Backspace, Reset)]),
];

static BASS_STEPS: &[Binding] = &[
    bind(
        "←→",
        "step",
        &[(Left, MoveStep(-1)), (Right, MoveStep(1)), (Char('h'), MoveStep(-1)), (Char('l'), MoveStep(1))],
    ),
    bind("↑↓", "pitch", &[(Up, Pitch(1)), (Down, Pitch(-1)), (Char('k'), Pitch(1)), (Char('j'), Pitch(-1))]),
    bind("Enter", "on/off", &[(Enter, ToggleNote)]),
    bind("a", "accent", &[(Char('a'), ToggleAccent)]),
    bind("s", "slide", &[(Char('s'), ToggleSlide)]),
    // The keys of write mode, where a and s play notes
    quiet("v b", "accent, slide", &[(Char('v'), ToggleAccent), (Char('b'), ToggleSlide)]),
    bind("o", "octave", &[(Char('o'), NextOctave)]),
    bind("t", "tie", &[(Char('t'), SetGate(Gate::Tie))]),
    bind("x", "rest", &[(Char('x'), SetGate(Gate::Rest))]),
    bind("r", "random", &[(Char('r'), Randomise)]),
    bind(
        "( ) %",
        "last step, triplets",
        &[(Char('('), ChangeLength(-1)), (Char(')'), ChangeLength(1)), (Char('%'), ToggleTriplets)],
    ),
    bind("C", "clear pattern", &[(Char('C'), ClearPattern)]),
    bind("* &", "clear locks, all locks", &[(Char('*'), ClearLocks), (Char('&'), ClearAllLocks)]),
];

static DRUM_STEPS: &[Binding] = &[
    bind(
        "←→",
        "step",
        &[(Left, MoveStep(-1)), (Right, MoveStep(1)), (Char('h'), MoveStep(-1)), (Char('l'), MoveStep(1))],
    ),
    bind(
        "↑↓",
        "voice",
        &[(Up, MoveVoice(-1)), (Down, MoveVoice(1)), (Char('k'), MoveVoice(-1)), (Char('j'), MoveVoice(1))],
    ),
    bind("Enter", "on/off", &[(Enter, ToggleHit)]),
    bind("a", "accent", &[(Char('a'), ToggleAccent)]),
    bind("m", "mute", &[(Char('m'), MuteVoice)]),
    bind("e", "every 4/2/1", &[(Char('e'), FillVoice)]),
    bind("c", "clear", &[(Char('c'), ClearVoice)]),
    quiet("x", "step off", &[(Char('x'), ClearHit)]),
    bind("r", "random", &[(Char('r'), Randomise)]),
    bind(
        "( ) %",
        "last step, triplets",
        &[(Char('('), ChangeLength(-1)), (Char(')'), ChangeLength(1)), (Char('%'), ToggleTriplets)],
    ),
    bind("C", "clear pattern", &[(Char('C'), ClearPattern)]),
];

static PATTERNS: &[Binding] = &[
    bind(
        "←→",
        "select",
        &[(Left, MoveSlot(-1)), (Right, MoveSlot(1)), (Char('h'), MoveSlot(-1)), (Char('l'), MoveSlot(1))],
    ),
    bind("Enter", "load", &[(Enter, Load)]),
    bind("e", "edit unheard", &[(Char('e'), EditSlot)]),
    bind("y", "copy", &[(Char('y'), Copy)]),
    bind("p", "paste", &[(Char('p'), Paste)]),
    bind("r", "random", &[(Char('r'), RandomiseSlot)]),
    bind("C", "clear", &[(Char('C'), ClearSlot)]),
];

static TRACK: &[Binding] = &[
    bind(
        "←→",
        "slot",
        &[(Left, MoveLink(-1)), (Right, MoveLink(1)), (Char('h'), MoveLink(-1)), (Char('l'), MoveLink(1))],
    ),
    bind(
        "↑↓",
        "pattern",
        &[
            (Up, ChangeLink(1)),
            (Down, ChangeLink(-1)),
            (Char('k'), ChangeLink(1)),
            (Char('j'), ChangeLink(-1)),
        ],
    ),
    bind("n", "new", &[(Char('n'), InsertLink)]),
    bind("x", "delete", &[(Char('x'), RemoveLink)]),
    bind("Enter", "track mode on/off", &[(Enter, ToggleTrackMode)]),
];

// The way out comes first, narrow screens cut off the end
static PIANO_KEYS: &[Binding] = &[
    bind("Esc", "done", &[(Esc, Close)]),
    bind("?", "help", &[(Char('?'), OpenHelp)]),
    bind("a-k", "play", &[]),
    bind(
        "v b o",
        "accent slide octave",
        &[(Char('v'), AccentWritten), (Char('b'), SlideWritten), (Char('o'), OctaveWritten)],
    ),
    bind(".", "rest", &[(Char('.'), WriteRest)]),
    bind("Ctrl+Z", "undo", &[(Ctrl('z'), Undo), (Ctrl('y'), Redo)]),
    bind(
        "↑↓",
        "lock knob to step",
        &[(Up, TurnLock(1)), (Down, TurnLock(-1)), (ShiftUp, TurnLock(10)), (ShiftDown, TurnLock(-10))],
    ),
    bind("Tab", "next knob", &[(Tab, NextLock(1)), (BackTab, NextLock(-1))]),
    bind("*", "clear locks", &[(Char('*'), ClearLocks)]),
    bind("Backspace", "back", &[(Backspace, MoveStep(-1)), (Left, MoveStep(-1)), (Right, MoveStep(1))]),
    quiet(
        "Space 0 i",
        "run, other machine, done",
        &[(Char(' '), RunStop), (Char('0'), Swap), (Char('i'), Close)],
    ),
];

static PAD_KEYS: &[Binding] = &[
    bind("Esc", "done", &[(Esc, Close)]),
    bind("?", "help", &[(Char('?'), OpenHelp)]),
    bind("a s d f", "BD SD LT HT", &[]),
    bind("g h j k", "CY CP OH CH", &[]),
    bind("Space", "run to record", &[(Char(' '), RunStop)]),
    bind("z", "undo", &[(Char('z'), Undo), (Ctrl('z'), Undo), (Ctrl('y'), Redo)]),
    quiet("0 i", "other machine, done", &[(Char('0'), Swap), (Char('i'), Close)]),
];

static JUMP_KEYS: &[Binding] =
    &[bind("a-z", "letter on the control", &[]), bind("Esc", "cancel", &[(Esc, Close)])];

static THEMES: &[Binding] = &[
    bind(
        "↑↓",
        "case",
        &[(Up, StepCase(-1)), (Down, StepCase(1)), (Char('k'), StepCase(-1)), (Char('j'), StepCase(1))],
    ),
    bind(
        "←→",
        "look",
        &[(Left, StepLook(-1)), (Right, StepLook(1)), (Char('h'), StepLook(-1)), (Char('l'), StepLook(1))],
    ),
    bind("b", "emblem", &[(Char('b'), NextEmblem)]),
    bind("Enter", "keep", &[(Enter, Close), (Char('T'), Close), (Char(' '), RunStop)]),
    bind("Esc", "undo", &[(Esc, CancelThemes), (Char('q'), CancelThemes)]),
];

/// The second question mark opens the list of all keys. There the arrows turn the pages
static HELP: &[Binding] = &[
    bind("?", "all keys, next page", &[(Char('?'), OpenHelp)]),
    bind(
        "↑↓",
        "page",
        &[
            (Up, TurnPage(-1)),
            (Down, TurnPage(1)),
            (Left, TurnPage(-1)),
            (Right, TurnPage(1)),
            (Char('k'), TurnPage(-1)),
            (Char('j'), TurnPage(1)),
            (Char('h'), TurnPage(-1)),
            (Char('l'), TurnPage(1)),
        ],
    ),
];

/// Every table with the place where its keys work, for the list of all keys.
pub static ALL: [(&str, &[Binding]); 14] = [
    ("EVERYWHERE", EVERYWHERE),
    ("EVERYWHERE AND IN WRITE MODE", LIVE),
    ("ON A KNOB", KNOBS),
    ("ON A SWITCH", SWITCHES),
    ("STEPS OF THE BASSLINE", BASS_STEPS),
    ("STEPS OF THE DRUMS", DRUM_STEPS),
    ("PATTERN", PATTERNS),
    ("TRACK", TRACK),
    ("WRITE MODE, BASSLINE", PIANO_KEYS),
    ("WRITE MODE, DRUMS", PAD_KEYS),
    ("AFTER THE COMMA", MUTE_KEYS),
    ("AFTER f", JUMP_KEYS),
    ("THEMES", THEMES),
    ("HELP", HELP),
];

pub fn bindings(context: Context) -> &'static [Binding] {
    match context {
        Context::Knobs => KNOBS,
        Context::Switches => SWITCHES,
        Context::BassSteps => BASS_STEPS,
        Context::DrumSteps => DRUM_STEPS,
        Context::Patterns => PATTERNS,
        Context::Track => TRACK,
        Context::Piano => PIANO_KEYS,
        Context::Pads => PAD_KEYS,
        Context::Mute => MUTE_KEYS,
        Context::Jump => JUMP_KEYS,
        Context::Themes => THEMES,
        Context::Help => HELP,
    }
}

pub fn find(context: Context, key: Key) -> Option<Command> {
    let look_in = |table: &[Binding]| {
        table.iter().flat_map(|b| b.keys).find(|(k, _)| *k == key).map(|(_, command)| *command)
    };
    if let Some(command) = look_in(bindings(context)) {
        return Some(command);
    }
    let playing = !matches!(context, Context::Mute | Context::Jump | Context::Themes | Context::Help);
    if let Some(command) = look_in(LIVE).filter(|_| playing) {
        return Some(command);
    }
    let letter = |keys: &str| match key {
        Char(c) => keys.find(c.to_ascii_lowercase()),
        _ => None,
    };
    match context {
        // Y and Z trade places on German keyboards, both are the same piano key
        Context::Piano if key == Char('z') => find(context, Char('y')),
        Context::Piano => letter(PIANO).map(|n| PlayNote(n as i8)),
        Context::Pads => letter(PADS).map(|n| Tap(n + 1)),
        Context::Mute => Some(letter(PADS).map_or(Close, |n| Mute(n + 1))),
        Context::Jump => Some(letter(JUMP).map_or(Close, JumpTo)),
        Context::Help => Some(Close),
        Context::Themes => None,
        _ => look_in(EVERYWHERE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_name_their_keys() {
        let keys = |b: &Binding| b.named_keys().into_iter().map(|(x, _, key)| (x, key)).collect::<Vec<_>>();
        let find = |list: &'static [Binding], label| list.iter().find(|b| b.label == label).unwrap();
        assert_eq!(keys(find(KNOBS, "Shift+↑↓")), [(6, ShiftUp), (7, ShiftDown)]);
        assert_eq!(keys(find(BASS_STEPS, "( ) %")), [(0, Char('(')), (2, Char(')')), (4, Char('%'))]);
        assert_eq!(keys(find(EVERYWHERE, "z Z")), [(0, Char('z')), (2, Char('Z'))]);
        assert_eq!(keys(find(EVERYWHERE, "1-9")), []);
        assert_eq!(keys(find(LIVE, ", a-k")), [(0, Char(','))]);
        assert_eq!(keys(find(PIANO_KEYS, "Ctrl+Z")), [(0, Ctrl('z'))]);
    }

    #[test]
    fn sections_do_not_hide_keys_that_work_everywhere() {
        use Context::*;
        for context in [Knobs, Switches, BassSteps, DrumSteps, Patterns, Track, Piano, Pads] {
            for (key, _) in bindings(context).iter().flat_map(|b| b.keys) {
                let everywhere: &[Binding] = if matches!(context, Piano | Pads) { &[] } else { EVERYWHERE };
                let taken = everywhere.iter().chain(LIVE).flat_map(|b| b.keys).any(|(k, _)| k == key);
                assert!(!taken, "{key:?} in {context:?}");
            }
        }
    }
}
