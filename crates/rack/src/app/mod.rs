//! State of the instrument. Keys, clicks and popups all turn into a [`Command`],
//! [`App::run`] is the only place that carries them out.

mod edit;
mod generate;
mod history;
mod live;
mod locks;
mod playback;
mod pointer;

pub use playback::{Position, Remote, Sound};
pub use pointer::Pointer;

use crate::controls::*;
use crate::keymap::{self, Context, Key};
use crate::skin::{Choice, Emblem, Skin};
use crate::song::*;
use edit::Clip;
use history::History;
use panelkit::HitMap;
use playback::Playback;
use pointer::Drag;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Command {
    // Anywhere
    RunStop,
    Swap,
    Front(Machine),
    MuteOther,
    Section(usize),
    NextSection(usize),
    StartWriting,
    Undo,
    Redo,
    Nudge(usize, i32),
    AccentAll,
    Quit,
    // Live, whatever is in front
    Mute(usize),
    StartMute,
    /// Gives the selected control its own keys, or takes them away
    Pin,
    PinControl(usize),
    TurnPinned(i32),
    QueueOther(i32),
    /// Click on a key in the key bar or the help
    Press(Key),
    /// Keeps the pattern in view while others play, or goes back to the one that plays
    ToggleFollow,
    Realign,
    // Popups and modes
    OpenJump,
    JumpTo(usize),
    /// In the help it goes on to the list of all keys, and there to the next page
    OpenHelp,
    TurnPage(i32),
    OpenThemes,
    CancelThemes,
    Close,
    /// Click inside of a popup that hits nothing
    Stay,
    StepCase(i32),
    PickCase(usize),
    StepLook(i32),
    PickLook(usize),
    NextEmblem,
    PickEmblem(usize),
    DarkMode,
    // Controls
    Walk(i32),
    Turn(i32),
    Reset,
    Cycle,
    Select(usize),
    Set(usize, i32),
    Grab(usize),
    // Steps of both machines
    MoveStep(i32),
    PickStep(usize),
    ToggleAccent,
    Randomise,
    ChangeLength(i32),
    ToggleTriplets,
    ClearPattern,
    // Bassline steps
    TurnLock(i32),
    NextLock(i32),
    ClearLocks,
    ClearAllLocks,
    Pitch(i32),
    ToggleNote,
    ToggleSlide,
    NextOctave,
    SetOctave(i8),
    SetGate(Gate),
    PlayNote(i8),
    WriteRest,
    // These three change the note that was just written
    AccentWritten,
    SlideWritten,
    OctaveWritten,
    AccentAt(usize),
    SlideAt(usize),
    // Drum steps
    MoveVoice(i32),
    PickVoice(usize),
    ToggleHit,
    /// Off stays off
    ClearHit,
    HitAt(usize, usize),
    MuteVoice,
    FillVoice,
    ClearVoice,
    Tap(usize),
    // Patterns and track
    MoveSlot(i32),
    Load,
    LoadSlot(usize),
    /// Opens the pattern under the cursor without playing it
    EditSlot,
    Copy,
    Paste,
    RandomiseSlot,
    ClearSlot,
    MoveLink(i32),
    PickLink(usize),
    ChangeLink(i32),
    InsertLink,
    RemoveLink,
    ToggleTrackMode,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Mode {
    Normal,
    /// Letters play: a keyboard on the bassline, pads on the drums
    Write,
    /// The next letter mutes a drum. Returns to playing with letters if that was on
    Mute {
        writing: bool,
    },
    Jump,
    /// Also returns to playing with letters
    Help {
        writing: bool,
        /// 0 for the keys that work here, from 1 the pages of the list of all keys
        page: usize,
    },
    /// Keeps the choice to return to
    Themes(Choice),
}

/// Cursors and playback position of one machine.
#[derive(Clone, Copy, Default)]
pub struct Deck {
    /// Shown and edited. Stopped, also the one a start begins with
    pub pattern: usize,
    /// Only counts while running, see [`App::sounding`]
    playing: usize,
    /// Keeps `pattern` in view, whatever plays
    pub held: bool,
    pub queued: Option<usize>,
    pub step: usize,
    /// Cursor in the pattern row
    pub slot: usize,
    /// Cursor in the chain
    pub link: usize,
    pub chain_pos: usize,
}

pub struct App {
    pub song: Song,
    pub skin: Skin,
    pub decks: [Deck; 2],
    pub machine: Machine,
    pub mode: Mode,
    pub voice: usize,
    /// Control with keys of its own, on either machine
    pub pinned: Option<usize>,
    pub message: String,
    /// Machine and pattern of the last message about a pattern that waits for its turn
    announced: Option<(Machine, usize)>,
    pub quit: bool,
    /// The last key was a q that only warned
    quit_asked: bool,
    pub hits: HitMap<Command>,
    pub playback: Playback,
    /// Focused section of each machine
    sections: [Section; 2],
    /// Selected control of each section with controls
    selected: [[usize; 6]; 2],
    history: History,
    clip: Option<Clip>,
    drag: Option<Drag>,
    /// Knob the arrows turn in write mode
    pub lock_knob: usize,
    /// Position of a knob while its turns are recorded
    recorded: Option<(usize, i32)>,
    /// Pattern and step of the last note or rest from the letter keys
    written: Option<(usize, usize)>,
    random: u32,
}

impl App {
    /// `seed` feeds the random patterns.
    pub fn new(song: Song, seed: u32) -> Self {
        let mut selected = Machine::ALL.map(|m| std::array::from_fn(|s| controls_of(m, Section::ALL[s])[0]));
        selected[0][0] = CUTOFF;
        selected[1][0] = BD_LEVEL;
        App {
            song,
            skin: Skin::default(),
            decks: [Deck::default(); 2],
            machine: Machine::Bass,
            mode: Mode::Normal,
            voice: 1,
            pinned: Some(RESO),
            message: "Ready. Space runs the pattern.".into(),
            announced: None,
            quit: false,
            quit_asked: false,
            hits: HitMap::default(),
            playback: Playback::default(),
            sections: [Section::Sound, Section::Steps],
            selected,
            history: History::default(),
            clip: None,
            drag: None,
            lock_knob: CUTOFF,
            recorded: None,
            written: None,
            random: seed | 1,
        }
    }

    pub fn section(&self) -> Section {
        self.sections[self.machine as usize]
    }

    pub fn is_focused(&self, machine: Machine, section: Section) -> bool {
        self.machine == machine && self.section() == section
    }

    pub fn deck(&self) -> &Deck {
        &self.decks[self.machine as usize]
    }

    fn deck_mut(&mut self) -> &mut Deck {
        &mut self.decks[self.machine as usize]
    }

    pub fn selected_control(&self) -> Option<usize> {
        self.selected[self.machine as usize].get(self.section() as usize).copied()
    }

    pub fn context(&self) -> Context {
        match (&self.mode, self.machine) {
            (Mode::Write, Machine::Bass) => Context::Piano,
            (Mode::Write, Machine::Drums) => Context::Pads,
            (Mode::Mute { .. }, _) => Context::Mute,
            (Mode::Jump, _) => Context::Jump,
            (Mode::Help { .. }, _) => Context::Help,
            (Mode::Themes(_), _) => Context::Themes,
            (Mode::Normal, _) => self.section_context(),
        }
    }

    pub fn section_context(&self) -> Context {
        match (self.section(), self.machine) {
            (Section::Steps, Machine::Bass) => Context::BassSteps,
            (Section::Steps, Machine::Drums) => Context::DrumSteps,
            (Section::Patterns, _) => Context::Patterns,
            (Section::Track, _) => Context::Track,
            _ if self.selected_control().is_some_and(|i| CONTROLS[i].is_switch()) => Context::Switches,
            _ => Context::Knobs,
        }
    }

    pub fn key(&mut self, key: Key) {
        self.message.clear();
        if let Some(command) = keymap::find(self.context(), key) {
            self.run(command);
        }
    }

    /// True if this key would leave the program now. A page has nothing to leave to.
    pub fn quits(&self, key: Key) -> bool {
        keymap::find(self.context(), key) == Some(Command::Quit)
    }

    pub fn run(&mut self, command: Command) {
        self.carry_out(command);
        self.quit_asked &= matches!(command, Command::Quit | Command::Press(_));
        self.settle();
    }

    fn carry_out(&mut self, command: Command) {
        use Command::*;
        match command {
            RunStop => self.run_stop(),
            Swap => self.bring_to_front(self.machine.other()),
            Front(machine) => self.bring_to_front(machine),
            MuteOther => self.mute_other(),
            Section(i) => self.focus(crate::controls::Section::ALL[i]),
            NextSection(by) => {
                let next = (self.section() as usize + by) % crate::controls::Section::ALL.len();
                self.focus(crate::controls::Section::ALL[next]);
            }
            StartWriting if self.is_writing() => self.carry_out(Close),
            StartWriting => self.start_writing(),
            Undo => self.step_back(false),
            Redo => self.step_back(true),
            Nudge(control, by) => self.turn(control, by),
            AccentAll => self.accent_all(),
            Quit if self.playback.running && !self.quit_asked => {
                self.quit_asked = true;
                self.message = "Still running. q again quits.".into();
            }
            Quit => self.quit = true,

            Mute(voice) => {
                self.end_mute();
                self.mute_voice(voice);
            }
            StartMute => self.mode = Mode::Mute { writing: self.is_writing() },
            Pin => match self.selected_control() {
                Some(control) => self.pin(control),
                None => self.message = "Select a knob first.".into(),
            },
            PinControl(control) => {
                self.select(control);
                self.pin(control);
            }
            TurnPinned(by) => self.turn_pinned(by),
            QueueOther(by) => self.queue_other(by),
            Press(key) => {
                if matches!(self.mode, Mode::Help { .. }) {
                    self.carry_out(Close);
                }
                self.key(key);
            }
            ToggleFollow => self.toggle_follow(),
            Realign => self.realign(),

            OpenJump => self.mode = Mode::Jump,
            JumpTo(n) => {
                self.mode = Mode::Normal;
                if let Some(control) = all_controls(self.machine).nth(n) {
                    self.select(control);
                }
            }
            OpenHelp => {
                self.mode = match self.mode {
                    Mode::Help { writing, page } => Mode::Help { writing, page: page + 1 },
                    _ => Mode::Help { writing: self.is_writing(), page: 0 },
                }
            }
            TurnPage(by) => match &mut self.mode {
                Mode::Help { page, .. } if *page > 0 => *page = (*page as i32 + by).max(1) as usize,
                _ => self.carry_out(Close),
            },
            OpenThemes => self.mode = Mode::Themes(self.skin.choice.clone()),
            CancelThemes => {
                if let Mode::Themes(before) = std::mem::replace(&mut self.mode, Mode::Normal) {
                    self.skin.choice = before;
                }
            }
            Close if matches!(self.mode, Mode::Mute { .. }) => self.end_mute(),
            Close if matches!(self.mode, Mode::Help { writing: true, .. }) => self.mode = Mode::Write,
            Close => {
                self.mode = Mode::Normal;
                self.recorded = None;
            }
            Stay => {}
            StepCase(by) => self.skin.step_case(by),
            PickCase(case) => self.skin.pick_case(case),
            StepLook(by) => {
                self.skin.step_look(by);
                self.message = format!("Look: {}", self.skin.choice.look.name());
            }
            PickLook(look) => self.skin.choice.look = panelkit::Look::ALL[look],
            NextEmblem => self.skin.pick_emblem(self.skin.emblem().next()),
            PickEmblem(i) => self.skin.pick_emblem(Emblem::ALL[i]),
            DarkMode => {
                self.skin.toggle_dark();
                self.message = format!("Case: {}", self.skin.case_name());
            }

            Walk(by) => self.walk(by),
            Turn(by) => self.with_selected(|app, i| app.turn(i, by)),
            Reset => {
                self.end_turn();
                self.with_selected(|app, i| app.set_control(i, CONTROLS[i].start));
            }
            Cycle => self.with_selected(|app, i| {
                if CONTROLS[i].is_switch() {
                    app.set_control(i, (app.song.knobs[i] + 1) % (CONTROLS[i].max + 1));
                }
            }),
            Select(control) | Grab(control) => self.select(control),
            Set(control, value) => {
                self.select(control);
                self.set_control(control, value);
            }

            MoveStep(by) => self.move_step(by),
            PickStep(step) => self.pick_step(step),
            ToggleAccent if self.machine == Machine::Drums => self.flip(0),
            ToggleAccent => self.edit_note(|s| s.accent = !s.accent),
            Randomise => self.randomise(self.deck().pattern),

            ChangeLength(by) => self.change_length(by),
            ToggleTriplets => self.toggle_triplets(),
            ClearPattern => self.clear(self.deck().pattern),

            TurnLock(by) => self.turn(self.lock_knob, by),
            NextLock(by) => self.next_lock(by),
            ClearLocks => self.clear_locks(),
            ClearAllLocks => self.clear_all_locks(),
            Pitch(by) => self.shift_pitch(by),
            ToggleNote => {
                // Keeps accent and slide, so the second press brings the same note back
                self.save();
                let step = self.bass_step();
                step.gate = if step.is_note() { Gate::Rest } else { Gate::Note };
                self.hear_step();
            }
            ToggleSlide => self.edit_note(|s| s.slide = !s.slide),
            NextOctave => self.edit_note(Step::next_octave),
            SetOctave(octave) => self.edit_note(|s| s.octave = if s.octave == octave { 0 } else { octave }),
            SetGate(gate) => self.set_gate(gate),
            PlayNote(note) => self.write_note(note),
            WriteRest => self.write_rest(),
            AccentWritten => self.edit_written(|s| s.accent = !s.accent),
            SlideWritten => self.edit_written(|s| s.slide = !s.slide),
            OctaveWritten => self.edit_written(Step::next_octave),
            AccentAt(step) => {
                self.pick_step(step);
                self.edit_note(|s| s.accent = !s.accent);
            }
            SlideAt(step) => {
                self.pick_step(step);
                self.edit_note(|s| s.slide = !s.slide);
            }

            MoveVoice(by) => self.voice = (self.voice as i32 + by).rem_euclid(VOICES.len() as i32) as usize,
            PickVoice(voice) => {
                self.focus(crate::controls::Section::Steps);
                self.voice = voice;
            }
            ToggleHit => self.flip(self.voice),
            HitAt(voice, step) => {
                self.pick_step(step);
                self.voice = voice;
                self.flip(voice);
            }
            MuteVoice => self.mute_voice(self.voice),
            FillVoice => self.fill_voice(),
            ClearHit => self.clear_hit(),
            ClearVoice => self.clear_voice(),
            Tap(voice) => self.tap(voice),

            MoveSlot(by) => {
                let slot = self.deck().slot as i32 + by;
                self.deck_mut().slot = slot.clamp(0, PATTERNS as i32 - 1) as usize;
            }
            Load => self.load(self.machine, self.deck().slot),
            LoadSlot(slot) => {
                self.focus(crate::controls::Section::Patterns);
                self.load(self.machine, slot);
            }
            EditSlot => self.edit_slot(),
            Copy => self.copy(),
            Paste => self.paste(),
            RandomiseSlot => self.randomise(self.deck().slot),
            ClearSlot => self.clear(self.deck().slot),
            MoveLink(by) => {
                let last = self.song.chains[self.machine as usize].len as i32 - 1;
                self.deck_mut().link = (self.deck().link as i32 + by).clamp(0, last) as usize;
            }
            PickLink(link) => {
                self.focus(crate::controls::Section::Track);
                self.deck_mut().link = link;
            }
            ChangeLink(by) => self.change_link(by),
            InsertLink => self.insert_link(),
            RemoveLink => self.remove_link(),
            ToggleTrackMode => {
                let mode = [MODE, DRUM_MODE][self.machine as usize];
                self.set_control(mode, 1 - self.song.knobs[mode]);
            }
        }
    }

    // Moving around

    /// Call when a pattern or chain may have become shorter.
    fn keep_cursors_inside(&mut self) {
        for machine in Machine::ALL {
            let (last, links) = (self.timing(machine).steps - 1, self.song.chains[machine as usize].len);
            let deck = &mut self.decks[machine as usize];
            deck.step = deck.step.min(last);
            deck.link = deck.link.min(links - 1);
        }
    }

    fn focus(&mut self, section: Section) {
        self.sections[self.machine as usize] = section;
    }

    fn select(&mut self, control: usize) {
        if LOCKABLE.contains(&control) {
            self.lock_knob = control;
        }
        let section = CONTROLS[control].section;
        self.focus(section);
        if self.selected_control() != Some(control) {
            self.end_turn();
        }
        self.selected[self.machine as usize][section as usize] = control;
    }

    fn with_selected(&mut self, change: impl FnOnce(&mut Self, usize)) {
        if let Some(i) = self.selected_control() {
            change(self, i);
        }
    }

    fn walk(&mut self, by: i32) {
        let Some(selected) = self.selected_control() else { return };
        let here = controls_of(self.machine, self.section());
        let at = here.iter().position(|i| *i == selected).unwrap_or(0) as i32 + by;
        // Sections in one row follow each other, so walking past the end crosses over
        let next = match (self.section(), usize::try_from(at).ok().and_then(|at| here.get(at))) {
            (_, Some(control)) => Some(control),
            (Section::Mods, _) if by > 0 => None,
            (Section::Select, _) if by < 0 => None,
            (section, _) if by > 0 => {
                Section::ALL.get(section as usize + 1).and_then(|s| controls_of(self.machine, *s).first())
            }
            (section, _) => (section as usize)
                .checked_sub(1)
                .and_then(|s| controls_of(self.machine, Section::ALL[s]).last()),
        };
        if let Some(control) = next {
            self.select(*control);
        }
    }

    fn bring_to_front(&mut self, machine: Machine) {
        if self.machine != machine {
            self.machine = machine;
            self.mode = Mode::Normal;
            self.recorded = None;
            self.message = format!("{} in front.", machine.name());
        }
    }

    fn start_writing(&mut self) {
        self.focus(Section::Steps);
        self.mode = Mode::Write;
        self.written = None;
    }
}

#[cfg(test)]
mod tests;
