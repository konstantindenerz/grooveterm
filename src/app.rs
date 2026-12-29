//! State of the interface and everything the keys and the mouse do.

use crate::audio::Audio;
use crate::controls::*;
use crate::engine::Msg;
use crate::song::*;
use crate::ui::theme::{Badge, Case, Look};
use crate::ui::{Act, Hit, JUMP_KEYS};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Position;
use std::time::{Duration, Instant};

const PIANO: &str = "awsedftgyhujk";
const TAPS: &str = "asdfghjk";
const SCOPE_LEN: usize = 2048;
const UNDO_LEN: usize = 200;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Normal,
    /// Letters play: a keyboard on the bassline, pads on the drums
    Write,
    Jump,
    Help,
}

/// Cursors and playback position of one machine.
#[derive(Clone, Copy, Default)]
pub struct Deck {
    pub pattern: usize,
    pub queued: Option<usize>,
    pub step: usize,
    /// Cursor in the pattern row
    pub slot: usize,
    /// Cursor in the chain
    pub link: usize,
    pub chain_pos: usize,
}

struct Drag {
    control: usize,
    x: u16,
    y: u16,
    value: i32,
    moved: bool,
}

#[derive(Clone, Copy)]
enum Clip {
    Bass(BassPattern),
    Drums(DrumPattern),
}

pub struct App {
    pub song: Song,
    pub decks: [Deck; 2],
    /// 1 to 9 on the bassline, 11 to 19 on the drums
    pub focus: usize,
    pub mode: Mode,
    pub voice: usize,
    pub case: Case,
    pub look: Look,
    pub badges: [Badge; 4],
    pub playing: bool,
    pub step: Option<usize>,
    pub message: String,
    pub half_blocks: bool,
    pub quit: bool,
    pub hits: Vec<Hit>,
    /// Selected control of each section
    selected: [usize; 17],
    last_focus: [usize; 2],
    light_case: Case,
    undo: Vec<Song>,
    redo: Vec<Song>,
    last_turn: Option<(usize, Instant)>,
    clip: Option<Clip>,
    drag: Option<Drag>,
    step_since: Instant,
    wave: Vec<f32>,
    audio: Option<Audio>,
    unsent: bool,
    random: u32,
}

impl App {
    pub fn new(song: Song) -> Self {
        let mut selected = std::array::from_fn(|s| section(s).first().copied().unwrap_or(0));
        selected[1] = CUTOFF;
        selected[11] = BD_LEVEL;
        let seed = std::time::UNIX_EPOCH.elapsed().map_or(1, |t| t.subsec_nanos());
        let mut app = App {
            song,
            decks: [Deck::default(); 2],
            focus: 1,
            mode: Mode::Normal,
            voice: 1,
            case: Case::Modded,
            look: Look::Night,
            badges: [Badge::Digits, Badge::Smiley, Badge::Digits, Badge::Smiley],
            playing: false,
            step: None,
            message: "Ready. Space runs the pattern.".into(),
            half_blocks: false,
            quit: false,
            hits: vec![],
            selected,
            last_focus: [1, 17],
            light_case: Case::Silver,
            undo: vec![],
            redo: vec![],
            last_turn: None,
            clip: None,
            drag: None,
            step_since: Instant::now(),
            wave: vec![],
            audio: None,
            unsent: false,
            random: seed | 1,
        };
        app.stop_following();
        app
    }

    pub fn connect(&mut self) {
        match Audio::start(self.song) {
            Ok(audio) => self.audio = Some(audio),
            Err(e) => self.message = format!("No sound: {e}"),
        }
    }

    // What the panels ask for

    pub fn on_drums(&self) -> bool {
        self.focus > 10
    }

    fn machine(&self) -> usize {
        self.on_drums() as usize
    }

    pub fn badge(&self) -> Badge {
        self.badges[self.case as usize]
    }

    pub fn selected_control(&self, section_id: usize) -> Option<usize> {
        (!section(section_id).is_empty()).then(|| self.selected[section_id])
    }

    pub fn is_selected(&self, control: usize) -> bool {
        self.selected_control(self.focus) == Some(control)
    }

    /// Blinks in quarters while running
    pub fn beat(&self) -> bool {
        self.playing && self.step.is_none_or(|s| s % 4 < 2)
    }

    pub fn scope(&self) -> &[f32] {
        &self.wave
    }

    // Audio

    /// Takes over what the sequencer did since the last frame.
    pub fn sync(&mut self) {
        let Some(audio) = &mut self.audio else { return };
        audio.read_samples(&mut self.wave);
        let extra = self.wave.len().saturating_sub(SCOPE_LEN);
        self.wave.drain(..extra);
        if self.unsent && audio.send(Msg::Song(self.song)) {
            self.unsent = false;
        }
        if !self.playing {
            return;
        }
        if let Some(at) = audio.position() {
            if self.step != Some(at.step) {
                self.step = Some(at.step);
                self.step_since = Instant::now();
            }
            for (m, deck) in self.decks.iter_mut().enumerate() {
                deck.pattern = at.pattern[m];
                deck.queued = at.queued[m];
                deck.chain_pos = at.chain_pos[m];
            }
        }
    }

    /// Sends the song first if it changed, so the message meets the state on screen.
    fn send(&mut self, msg: Msg) {
        if let Some(audio) = &mut self.audio {
            if self.unsent {
                self.unsent = !audio.send(Msg::Song(self.song));
            }
            audio.send(msg);
        }
    }

    fn changed(&mut self) {
        self.unsent = true;
    }

    fn run_stop(&mut self) {
        self.playing = !self.playing;
        if self.playing {
            self.send(Msg::Run(self.decks.map(|d| d.pattern)));
            self.message = "Running.".into();
        } else {
            self.send(Msg::Stop);
            self.stop_following();
            self.message = "Stopped.".into();
        }
    }

    fn stop_following(&mut self) {
        self.step = None;
        for deck in &mut self.decks {
            deck.queued = None;
            deck.chain_pos = 0;
        }
    }

    fn hear_step(&mut self) {
        let step = *self.bass_step();
        if !self.playing && step.is_note() {
            let accent = step.accent || self.song.accent_all;
            self.send(Msg::Audition { semitone: step.semitone(), accent });
        }
    }

    fn strike(&mut self, voice: usize, skip: Option<usize>) {
        if voice > 0 {
            let deck = self.decks[DRUMS];
            let accent = self.song.drums[deck.pattern][0] >> deck.step & 1 == 1;
            self.send(Msg::Strike { voice, accent, skip });
        }
    }

    // Undo

    fn save(&mut self) {
        if self.undo.len() == UNDO_LEN {
            self.undo.remove(0);
        }
        self.undo.push(self.song);
        self.redo.clear();
        self.last_turn = None;
        self.changed();
    }

    /// A run of small turns on one control counts as one change.
    fn save_turn(&mut self, control: usize) {
        let now = Instant::now();
        let same = self.last_turn.is_some_and(|(c, t)| c == control && now - t < Duration::from_millis(900));
        if !same {
            self.save();
        }
        self.last_turn = Some((control, now));
        self.changed();
    }

    fn step_back(&mut self, forward: bool) {
        let (from, to) =
            if forward { (&mut self.redo, &mut self.undo) } else { (&mut self.undo, &mut self.redo) };
        let Some(song) = from.pop() else {
            self.message = format!("Nothing to {}.", if forward { "redo" } else { "undo" });
            return;
        };
        to.push(self.song);
        // Mutes are part of playing, not of editing
        self.song = Song {
            voice_muted: self.song.voice_muted,
            machine_muted: self.song.machine_muted,
            accent_all: self.song.accent_all,
            ..song
        };
        for (deck, chain) in self.decks.iter_mut().zip(&self.song.chains) {
            deck.link = deck.link.min(chain.len - 1);
        }
        self.last_turn = None;
        self.message = if forward { "Redone." } else { "Undone." }.into();
        self.changed();
    }

    // Editing

    fn bass_step(&mut self) -> &mut Step {
        let deck = self.decks[BASS];
        &mut self.song.bass[deck.pattern][deck.step]
    }

    fn drum_pattern(&mut self) -> &mut DrumPattern {
        &mut self.song.drums[self.decks[DRUMS].pattern]
    }

    fn set_control(&mut self, i: usize, value: i32) {
        self.save_turn(i);
        self.song.knobs[i] = value.clamp(CONTROLS[i].min, CONTROLS[i].max);
    }

    fn turn(&mut self, i: usize, by: i32) {
        self.set_control(i, self.song.knobs[i] + by);
        if self.playing {
            return;
        }
        // Stopped, a drum knob plays its voice
        let voice = match i {
            BD_LEVEL | BD_TUNE | BD_DECAY => 1,
            SD_LEVEL | SNAPPY => 2,
            TOM_LEVEL => 3,
            TOM_TUNE => 4,
            CYMBAL_LEVEL => 5,
            HAT_LEVEL | HAT_DECAY => 7,
            _ => return,
        };
        self.strike(voice, None);
    }

    /// Changes the note under the cursor, if there is one.
    fn edit_note(&mut self, change: impl Fn(&mut Step)) {
        if !self.bass_step().is_note() {
            self.message = "No note on this step.".into();
            return;
        }
        self.save();
        change(self.bass_step());
        self.hear_step();
    }

    fn write_note(&mut self, note: i8) {
        self.save();
        let step = self.bass_step();
        step.note = note;
        step.gate = Gate::Note;
        self.hear_step();
        if self.mode == Mode::Write {
            self.move_step(1);
        }
    }

    fn set_gate(&mut self, gate: Gate) {
        self.save();
        self.bass_step().gate = gate;
        self.hear_step();
    }

    fn move_step(&mut self, by: i32) {
        let deck = &mut self.decks[(self.focus > 10) as usize];
        deck.step = (deck.step as i32 + by).rem_euclid(STEPS as i32) as usize;
    }

    fn flip(&mut self, voice: usize) {
        self.save();
        let bit = 1 << self.decks[DRUMS].step;
        let row = &mut self.drum_pattern()[voice];
        *row ^= bit;
        if *row & bit != 0 && !self.playing {
            self.strike(voice, None);
        }
    }

    /// Plays a voice by hand. While running it is also written to the nearest step.
    fn tap(&mut self, voice: usize) {
        self.voice = voice;
        let mut skip = None;
        if let (true, Some(step)) = (self.playing, self.step) {
            let half = Duration::from_secs_f64(7.5 / self.song.knobs[TEMPO] as f64);
            let ahead = self.step_since.elapsed() > half;
            let target = (step + ahead as usize) % STEPS;
            skip = ahead.then_some(target);
            self.save();
            self.drum_pattern()[voice] |= 1 << target;
            self.decks[DRUMS].step = target;
        }
        self.strike(voice, skip);
    }

    /// Every fourth step, every second, all, none
    fn fill_voice(&mut self) {
        const FILLS: [u16; 4] = [0x1111, 0x5555, 0xffff, 0];
        self.save();
        let voice = self.voice;
        let row = &mut self.drum_pattern()[voice];
        let next = FILLS.iter().position(|f| f == row).map_or(0, |i| (i + 1) % 4);
        *row = FILLS[next];
    }

    fn load(&mut self, slot: usize) {
        let m = self.machine();
        let deck = &mut self.decks[m];
        deck.slot = slot;
        if self.playing && !self.song.in_track_mode(m) {
            let queued = (slot != deck.pattern).then_some(slot);
            deck.queued = queued;
            self.message =
                queued.map_or(String::new(), |q| format!("Pattern {} starts at the end of the bar.", q + 1));
            self.send(Msg::Queue(m, queued));
        } else if self.playing {
            self.message = "The track decides while it runs. Enter in TRACK goes back to patterns.".into();
        } else {
            deck.pattern = slot;
            self.message = format!("Pattern {} loaded.", slot + 1);
        }
    }

    fn copy(&mut self) {
        let slot = self.decks[self.machine()].slot;
        self.clip = Some(if self.on_drums() {
            Clip::Drums(self.song.drums[slot])
        } else {
            Clip::Bass(self.song.bass[slot])
        });
        self.message = format!("Pattern {} copied.", slot + 1);
    }

    fn paste(&mut self) {
        let slot = self.decks[self.machine()].slot;
        match (self.clip, self.on_drums()) {
            (Some(Clip::Bass(p)), false) => {
                self.save();
                self.song.bass[slot] = p;
            }
            (Some(Clip::Drums(p)), true) => {
                self.save();
                self.song.drums[slot] = p;
            }
            (Some(_), _) => {
                self.message = "That pattern belongs to the other machine.".into();
                return;
            }
            (None, _) => {
                self.message = "Nothing copied yet.".into();
                return;
            }
        }
        self.message = format!("Pasted into pattern {}.", slot + 1);
    }

    /// True in `percent` of the calls.
    fn chance(&mut self, percent: u32) -> bool {
        self.pick(100) < percent as usize
    }

    fn pick(&mut self, n: usize) -> usize {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        (self.random >> 8) as usize % n
    }

    fn randomise(&mut self, slot: usize) {
        self.save();
        if self.on_drums() {
            self.song.drums[slot] = self.random_beat();
        } else {
            self.song.bass[slot] = self.random_line();
        }
        self.message = format!("Pattern {} randomised. z undoes it.", slot + 1);
    }

    /// Mostly the root, the rest from the minor pentatonic scale.
    fn random_line(&mut self) -> BassPattern {
        const NOTES: [i8; 9] = [0, 0, 0, 0, 3, 5, 7, 10, 12];
        let mut line = [Step::REST; STEPS];
        for (i, step) in line.iter_mut().enumerate() {
            *step = Step {
                note: if i == 0 { 0 } else { NOTES[self.pick(NOTES.len())] },
                octave: if self.chance(16) { 1 } else { -(self.chance(18) as i8) },
                accent: self.chance(28),
                slide: self.chance(24),
                gate: match () {
                    _ if i > 0 && self.chance(16) => Gate::Rest,
                    _ if i > 0 && self.chance(6) => Gate::Tie,
                    _ => Gate::Note,
                },
            };
        }
        line
    }

    fn random_beat(&mut self) -> DrumPattern {
        // One digit per step, 9 always plays
        let bass = if self.chance(60) { "9001900190019012" } else { "9002003080300200" };
        let clap = if self.chance(40) { "0000900000009000" } else { "" };
        [
            "2020202020202020",
            bass,
            "0000900100009002",
            "0000001000100010",
            "0000000100010100",
            "1000000000000000",
            clap,
            "0080008000800080",
            "8282828282828284",
        ]
        .map(|odds| {
            odds.bytes().enumerate().fold(0, |row, (i, c)| {
                let odds = (c - b'0') as u32 * 100 / 9;
                row | (self.chance(odds) as u16) << i
            })
        })
    }

    // Moving around

    fn focus_on(&mut self, control: usize) {
        let shared = matches!(control, TEMPO | SHUFFLE) && self.on_drums();
        self.focus = CONTROLS[control].section + if shared { 10 } else { 0 };
        self.selected[self.focus] = control;
    }

    fn go_to_machine(&mut self, machine: usize) {
        let now = self.machine();
        if now == machine {
            return;
        }
        self.last_focus[now] = self.focus;
        self.focus = self.last_focus[machine];
        self.mode = Mode::Normal;
        self.message = ["Bassline in front.", "Drums in front."][machine].into();
    }

    /// Mutes the machine in the background. If the one in front is silent, it comes back first.
    fn mute_other(&mut self) {
        let front = self.machine();
        let other = if self.song.machine_muted[front] { front } else { 1 - front };
        let muted = &mut self.song.machine_muted[other];
        *muted = !*muted;
        self.message =
            format!("{}{}", ["Bassline", "Drums"][other], if *muted { " muted." } else { " back in." });
        self.changed();
    }

    fn mute_voice(&mut self) {
        let muted = &mut self.song.voice_muted[self.voice];
        *muted = !*muted;
        self.message = format!("{}{}", VOICES[self.voice].1, if *muted { " muted." } else { " back in." });
        self.changed();
    }

    fn accent_all(&mut self) {
        self.song.accent_all = !self.song.accent_all;
        let what = if self.song.accent_all { "every note is accented" } else { "accents follow the pattern" };
        self.message = format!("Bassline: {what}.");
        self.changed();
    }

    fn next_case(&mut self) {
        self.case = Case::ALL[(self.case as usize + 1) % 4];
        if self.case != Case::Modded {
            self.light_case = self.case;
        }
        self.message = format!("Case: {}", self.case.name());
    }

    fn dark_mode(&mut self) {
        self.case = if self.case == Case::Modded { self.light_case } else { Case::Modded };
        self.message = format!("Case: {}", self.case.name());
    }

    // Keys

    pub fn key(&mut self, e: KeyEvent) {
        self.message.clear();
        if e.modifiers.contains(KeyModifiers::CONTROL) {
            self.quit = e.code == KeyCode::Char('c');
            return;
        }
        if e.modifiers.contains(KeyModifiers::ALT) {
            return;
        }
        match self.mode {
            Mode::Help => self.mode = Mode::Normal,
            Mode::Jump => self.jump_key(e.code),
            _ if e.code == KeyCode::Char('0') => self.go_to_machine(1 - self.machine()),
            Mode::Write if self.on_drums() => self.pad_key(e.code),
            Mode::Write => self.piano_key(e.code),
            Mode::Normal => self.normal_key(e),
        }
    }

    fn jump_key(&mut self, code: KeyCode) {
        self.mode = Mode::Normal;
        let KeyCode::Char(c) = code else { return };
        let first = self.machine() * 10 + 1;
        let mut controls = (first..first + 6).flat_map(section);
        if let Some(i) = JUMP_KEYS.find(c.to_ascii_lowercase()).and_then(|n| controls.nth(n)) {
            self.focus_on(*i);
        }
    }

    fn pad_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('i') => self.mode = Mode::Normal,
            KeyCode::Char(' ') => self.run_stop(),
            KeyCode::Char('z') => self.step_back(false),
            KeyCode::Char(c) => {
                if let Some(v) = TAPS.find(c.to_ascii_lowercase()) {
                    self.tap(v + 1);
                }
            }
            _ => {}
        }
    }

    fn piano_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('i') => self.mode = Mode::Normal,
            KeyCode::Char(' ') => self.run_stop(),
            KeyCode::Char('.') => {
                self.set_gate(Gate::Rest);
                self.move_step(1);
            }
            KeyCode::Backspace | KeyCode::Left => self.move_step(-1),
            KeyCode::Right => self.move_step(1),
            KeyCode::Char(c) => {
                // Y and Z trade places on German keyboards, both are the same piano key
                let c = if c == 'z' { 'y' } else { c };
                if let Some(note) = PIANO.find(c) {
                    self.write_note(note as i8);
                }
            }
            _ => {}
        }
    }

    fn normal_key(&mut self, e: KeyEvent) {
        let shift = e.modifiers.contains(KeyModifiers::SHIFT);
        let key = match (e.code, shift) {
            (KeyCode::Left, false) => 'h',
            (KeyCode::Right, false) => 'l',
            (KeyCode::Up, false) => 'k',
            (KeyCode::Down, false) => 'j',
            (KeyCode::Left, true) => 'H',
            (KeyCode::Right, true) => 'L',
            (KeyCode::Up, true) => 'K',
            (KeyCode::Down, true) => 'J',
            (KeyCode::Enter, _) => '\n',
            (KeyCode::Backspace, _) => '\x08',
            (KeyCode::Tab, _) => return self.next_section(1),
            (KeyCode::BackTab, _) => return self.next_section(8),
            (KeyCode::Char(c), _) => c,
            _ => return,
        };
        match key {
            '1'..='9' => self.focus = self.machine() * 10 + key as usize - '0' as usize,
            'H' => self.go_to_machine(BASS),
            'L' => self.go_to_machine(DRUMS),
            'M' => self.mute_other(),
            ' ' => self.run_stop(),
            'f' => {
                self.mode = Mode::Jump;
                self.message = "Jump: type the letter shown on a control.".into();
            }
            'i' => self.start_writing(),
            'z' => self.step_back(false),
            'Z' => self.step_back(true),
            '+' | '=' => self.turn(TEMPO, 1),
            '-' => self.turn(TEMPO, -1),
            'A' => self.accent_all(),
            'D' => self.dark_mode(),
            'T' => self.next_case(),
            'v' => {
                self.look = Look::ALL[(self.look as usize + 1) % 4];
                self.message = format!("Look: {}", self.look.name());
            }
            'b' => {
                let badge = &mut self.badges[self.case as usize];
                *badge = if *badge == Badge::Digits { Badge::Smiley } else { Badge::Digits };
                self.message = format!("Badge on {}: {}", self.case.name(), badge.name());
            }
            '?' => self.mode = Mode::Help,
            'q' => self.quit = true,
            _ => self.section_key(key),
        }
    }

    fn next_section(&mut self, by: usize) {
        let base = self.machine() * 10;
        self.focus = base + (self.focus - base - 1 + by) % 9 + 1;
    }

    fn start_writing(&mut self) {
        self.focus = self.machine() * 10 + 7;
        self.mode = Mode::Write;
        self.message = if self.on_drums() {
            "Tap mode: a s d f g h j k play the voices. Start with Space to record."
        } else {
            "Write mode: a w s e d f t g y h u j k play C to C."
        }
        .into();
    }

    fn section_key(&mut self, key: char) {
        let dx = (key == 'l') as i32 - (key == 'h') as i32;
        let dy = (key == 'k') as i32 - (key == 'j') as i32;
        match self.focus {
            7 => self.bass_step_key(key, dx, dy),
            17 => self.drum_step_key(key, dx, dy),
            8 | 18 => self.pattern_key(key, dx),
            9 | 19 => self.track_key(key, dx, dy),
            _ => self.control_key(key, dx, dy),
        }
    }

    fn control_key(&mut self, key: char, dx: i32, dy: i32) {
        let i = self.selected[self.focus];
        let switch = CONTROLS[i].is_switch();
        // Knobs sit side by side, switches on top of each other
        let (walk, by) = if switch { (-dy, dx) } else { (dx, dy) };
        if walk != 0 {
            self.walk(walk);
        }
        if by != 0 {
            self.turn(i, by);
        }
        match key {
            'J' if !switch => self.turn(i, -10),
            'K' if !switch => self.turn(i, 10),
            '\n' if switch => self.set_control(i, (self.song.knobs[i] + 1) % (CONTROLS[i].max + 1)),
            '\x08' => self.set_control(i, CONTROLS[i].start),
            _ => {}
        }
    }

    fn walk(&mut self, by: i32) {
        let controls = section(self.focus);
        let at = controls.iter().position(|i| *i == self.selected[self.focus]).unwrap_or(0);
        let to = at as i32 + by;
        // The first two sections share a row, so walking past the end crosses over
        match (self.focus % 10, controls.get(to as usize)) {
            (_, Some(i)) => self.selected[self.focus] = *i,
            (1, _) if by > 0 => self.focus_on(section(self.focus + 1)[0]),
            (2, _) if by < 0 => self.focus_on(*section(self.focus - 1).last().unwrap()),
            _ => {}
        }
    }

    fn bass_step_key(&mut self, key: char, dx: i32, dy: i32) {
        self.move_step(dx);
        if dy != 0 {
            self.save();
            let step = self.bass_step();
            if step.is_note() {
                step.note = (step.note + dy as i8).clamp(0, 12);
            } else {
                step.gate = Gate::Note;
            }
            self.hear_step();
        }
        match key {
            '\n' => {
                let gate = if self.bass_step().is_note() { Gate::Rest } else { Gate::Note };
                self.set_gate(gate);
            }
            'a' => self.edit_note(|s| s.accent = !s.accent),
            's' => self.edit_note(|s| s.slide = !s.slide),
            'o' => self.edit_note(|s| s.octave = if s.octave == 1 { -1 } else { s.octave + 1 }),
            't' => self.set_gate(Gate::Tie),
            'x' => self.set_gate(Gate::Rest),
            'r' => self.randomise(self.decks[BASS].pattern),
            _ => {}
        }
    }

    fn drum_step_key(&mut self, key: char, dx: i32, dy: i32) {
        self.move_step(dx);
        let voices = VOICES.len() as i32;
        self.voice = (self.voice as i32 - dy).rem_euclid(voices) as usize;
        match key {
            '\n' => self.flip(self.voice),
            'a' => self.flip(0),
            'm' => self.mute_voice(),
            'e' => self.fill_voice(),
            'c' | 'x' => {
                self.save();
                let voice = self.voice;
                self.drum_pattern()[voice] = 0;
            }
            'r' => self.randomise(self.decks[DRUMS].pattern),
            _ => {}
        }
    }

    fn pattern_key(&mut self, key: char, dx: i32) {
        let deck = &mut self.decks[(self.focus > 10) as usize];
        deck.slot = (deck.slot as i32 + dx).clamp(0, PATTERNS as i32 - 1) as usize;
        let slot = deck.slot;
        match key {
            '\n' => self.load(slot),
            'y' => self.copy(),
            'p' => self.paste(),
            'r' => self.randomise(slot),
            _ => {}
        }
    }

    fn track_key(&mut self, key: char, dx: i32, dy: i32) {
        let m = self.machine();
        let last = self.song.chains[m].len as i32 - 1;
        self.decks[m].link = (self.decks[m].link as i32 + dx).clamp(0, last) as usize;
        let link = self.decks[m].link;
        if dy != 0 {
            self.save();
            let p = &mut self.song.chains[m].slots[link];
            *p = (*p as i32 + dy).rem_euclid(PATTERNS as i32) as u8;
        }
        match key {
            'n' => {
                self.save();
                self.song.chains[m].insert(link);
                self.decks[m].link = (link + 1).min(self.song.chains[m].len - 1);
            }
            'x' => {
                self.save();
                self.song.chains[m].remove(link);
                self.decks[m].link = link.min(self.song.chains[m].len - 1);
            }
            '\n' => {
                let mode = [MODE, DRUM_MODE][m];
                self.set_control(mode, 1 - self.song.knobs[mode]);
            }
            _ => {}
        }
    }

    // Mouse

    pub fn mouse(&mut self, e: MouseEvent) {
        if self.mode == Mode::Help {
            if matches!(e.kind, MouseEventKind::Down(_)) {
                self.mode = Mode::Normal;
            }
            return;
        }
        let at = Position::new(e.column, e.row);
        let hit = self.hits.iter().rev().find(|h| h.area.contains(at)).copied();
        match (e.kind, hit) {
            (MouseEventKind::Down(MouseButton::Left), Some(hit)) => {
                self.message.clear();
                if let Act::Knob(i) = hit.act {
                    self.focus_on(i);
                    let value = self.song.knobs[i];
                    self.drag = Some(Drag { control: i, x: e.column, y: e.row, value, moved: false });
                } else {
                    self.act(hit.act);
                }
            }
            (MouseEventKind::Drag(_), _) => {
                let Some(d) = &mut self.drag else { return };
                let k = &CONTROLS[d.control];
                // Up and down for the range, sideways for single steps
                let coarse = (d.y as i32 - e.row as i32) * (k.max - k.min) / 16;
                let fine = e.column as i32 - d.x as i32;
                d.moved |= coarse != 0 || fine != 0;
                let (i, value) = (d.control, d.value + coarse + fine);
                self.set_control(i, value);
            }
            (MouseEventKind::Up(_), _) => {
                let clicked = self.drag.take().filter(|d| !d.moved);
                if let (Some(d), Some(hit)) = (clicked, hit) {
                    let right = d.x >= hit.area.x + hit.area.width / 2;
                    self.turn(d.control, if right { 5 } else { -5 });
                }
            }
            (MouseEventKind::ScrollUp | MouseEventKind::ScrollDown, Some(Hit { act: Act::Knob(i), .. })) => {
                self.focus_on(i);
                self.turn(i, if e.kind == MouseEventKind::ScrollUp { 1 } else { -1 });
            }
            _ => {}
        }
    }

    fn act(&mut self, act: Act) {
        let steps = self.machine() * 10 + 7;
        match act {
            Act::Focus(s) => self.focus = s,
            Act::Select(i) | Act::Knob(i) => self.focus_on(i),
            Act::Switch(i, value) => {
                self.focus_on(i);
                self.set_control(i, value);
            }
            Act::AccentAll => self.accent_all(),
            Act::RunStop => self.run_stop(),
            Act::WriteMode if self.mode == Mode::Write => self.mode = Mode::Normal,
            Act::WriteMode => self.start_writing(),
            Act::Note(note) => {
                self.focus = steps;
                self.write_note(note);
            }
            Act::Gate(gate) => {
                self.focus = steps;
                self.set_gate(gate);
            }
            Act::Octave(o) => {
                self.focus = steps;
                self.edit_note(|s| s.octave = if s.octave == o { 0 } else { o });
            }
            Act::Accent(i) | Act::Slide(i) => {
                self.focus = steps;
                self.decks[BASS].step = i;
                let accent = matches!(act, Act::Accent(_));
                self.edit_note(|s| if accent { s.accent = !s.accent } else { s.slide = !s.slide });
            }
            Act::Step(i) => {
                self.focus = steps;
                self.decks[BASS].step = i;
            }
            Act::Voice(v) => {
                self.focus = steps;
                // The second click on a voice mutes it
                if self.voice == v {
                    self.mute_voice();
                }
                self.voice = v;
            }
            Act::Hit(v, i) => {
                self.focus = steps;
                self.voice = v;
                self.decks[DRUMS].step = i;
                self.flip(v);
            }
            Act::Pattern(i) => {
                self.focus = steps + 1;
                self.load(i);
            }
            Act::Link(i) => {
                self.focus = steps + 2;
                self.decks[self.focus / 10].link = i;
            }
            Act::Swap => self.go_to_machine(1 - self.machine()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui;
    use ratatui::{Terminal, backend::TestBackend};

    fn app() -> App {
        App::new(Song::default())
    }

    fn press(app: &mut App, keys: &str) {
        for c in keys.chars() {
            let code = match c {
                '\n' => KeyCode::Enter,
                '\x1b' => KeyCode::Esc,
                '\x08' => KeyCode::Backspace,
                c => KeyCode::Char(c),
            };
            app.key(KeyEvent::new(code, KeyModifiers::NONE));
        }
    }

    fn draw(app: &App, w: u16, h: u16) -> Vec<Hit> {
        let mut hits = vec![];
        let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
        terminal.draw(|f| hits = ui::draw(f, app)).unwrap();
        hits
    }

    #[test]
    fn every_control_can_be_jumped_to() {
        for machine in [BASS, DRUMS] {
            let first = machine * 10 + 1;
            let controls: Vec<_> = (first..first + 6).flat_map(section).collect();
            for (i, letter) in controls.iter().zip(JUMP_KEYS.chars()) {
                let mut app = app();
                app.go_to_machine(machine);
                press(&mut app, &format!("f{letter}"));
                assert!(app.is_selected(**i), "{} on {machine}", CONTROLS[**i].name);
                assert_eq!(app.machine(), machine);
            }
        }
    }

    #[test]
    fn arrows_reach_every_control_of_a_section() {
        for s in (1..7).chain(11..17) {
            let controls = section(s);
            let mut app = app();
            app.focus_on(controls[0]);
            app.focus = s;
            app.selected[s] = controls[0];
            let next = if CONTROLS[controls[0]].is_switch() { "j" } else { "l" };
            for i in controls {
                assert_eq!(app.selected[s], *i);
                press(&mut app, next);
            }
        }
    }

    #[test]
    fn undo_covers_notes_hits_and_knobs() {
        let mut app = app();
        let start = app.song;
        press(&mut app, "2K7klakso0jj\na1Kr");
        app.focus = 18;
        press(&mut app, "lllr");
        assert_ne!(app.song, start);
        for _ in 0..30 {
            press(&mut app, "z");
        }
        assert_eq!(app.song, start);
        for _ in 0..30 {
            press(&mut app, "Z");
        }
        assert_ne!(app.song, start);
    }

    #[test]
    fn write_mode_plays_the_letters_as_keys() {
        let mut app = app();
        press(&mut app, "iawz.\x1b");
        let line = app.song.bass[0];
        assert_eq!(line[..3].iter().map(|s| s.note).collect::<Vec<_>>(), [0, 1, 8]);
        assert_eq!(line[3].gate, Gate::Rest);
        assert_eq!(app.decks[BASS].step, 4);
        assert_eq!(app.mode, Mode::Normal);
    }

    #[test]
    fn no_key_panics_anywhere() {
        let keys = "hjklHLJK\n\x08aosxtrnypmecbvTDAMZz+-?.iq\x1b ";
        for focus in (1..10).chain(11..20) {
            for (i, a) in keys.chars().enumerate() {
                let mut app = app();
                app.focus = focus;
                press(&mut app, &format!("{a}{}", &keys[i..]));
                draw(&app, 136, 34);
            }
        }
    }

    #[test]
    fn draws_in_every_look_and_size() {
        for look in Look::ALL {
            for case in Case::ALL {
                for focus in [1, 17] {
                    let mut app = app();
                    (app.look, app.case, app.focus) = (look, case, focus);
                    assert!(draw(&app, 186, 50).iter().any(|h| h.act == Act::Swap));
                    assert!(!draw(&app, 120, 34).is_empty());
                    assert!(draw(&app, 80, 24).is_empty());
                }
            }
        }
    }

    #[test]
    fn a_click_sets_the_step_under_the_mouse() {
        let mut app = app();
        app.go_to_machine(DRUMS);
        app.hits = draw(&app, 136, 34);
        let hit = *app.hits.iter().find(|h| h.act == Act::Hit(2, 5)).unwrap();
        let down = MouseEventKind::Down(MouseButton::Left);
        let e =
            MouseEvent { kind: down, column: hit.area.x + 1, row: hit.area.y, modifiers: KeyModifiers::NONE };
        app.mouse(e);
        assert_eq!(app.song.drums[0][2], 1 << 5);
    }
}
