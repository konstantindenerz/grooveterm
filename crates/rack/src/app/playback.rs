use super::{App, Mode};
use crate::controls::{CONTROLS, Machine, TEMPO};
use crate::engine::Msg;
use crate::song::*;
use std::time::Duration;

const SCOPE_LEN: usize = 2048;

/// Where the engine runs. The terminal program puts a sound card behind it.
pub trait Sound {
    /// False if the message has to be sent again.
    fn send(&mut self, msg: Msg) -> bool;
    /// `None` while stopped.
    fn position(&self) -> Option<Position>;
    /// How long ago each machine reached the step of `position`. Zero if that is not known.
    fn step_age(&self) -> [Duration; 2] {
        [Duration::ZERO; 2]
    }
    /// Appends what was played since the last call.
    fn read(&mut self, into: &mut Vec<f32>);
    /// What another device changed since the last call.
    fn remote(&mut self) -> Option<Remote> {
        None
    }
}

/// Actions of a device that this one follows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Remote {
    Started,
    Stopped,
    /// Beats per minute
    Tempo(i32),
    ClockLost,
    /// The sound card is gone
    SoundLost,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Position {
    pub step: [usize; 2],
    pub half_beat: usize,
    pub pattern: [usize; 2],
    pub queued: [Option<usize>; 2],
    pub chain_pos: [usize; 2],
}

/// What the interface knows about the running engine.
#[derive(Default)]
pub struct Playback {
    pub running: bool,
    pub step: [Option<usize>; 2],
    half_beat: usize,
    /// Latest output, for the display
    pub wave: Vec<f32>,
    sound: Option<Box<dyn Sound>>,
    /// The song changed and the engine does not know yet
    unsent: bool,
    /// Messages the engine had no room for
    waiting: Vec<Msg>,
    /// Patterns the engine would start with
    cued: Option<[usize; 2]>,
    /// Queued patterns the engine has not confirmed yet
    asked: [Option<Option<usize>>; 2],
    now: Duration,
    step_since: [Duration; 2],
}

impl Playback {
    /// Sends what is overdue, the song first. False if something is left.
    fn catch_up(&mut self, song: Song) -> bool {
        let Some(sound) = &mut self.sound else { return false };
        if self.unsent {
            self.unsent = !sound.send(Msg::Song(song));
        }
        while !self.unsent && self.waiting.first().is_some_and(|msg| sound.send(*msg)) {
            self.waiting.remove(0);
        }
        !self.unsent && self.waiting.is_empty()
    }

    /// Keeps a message for later if it still matters then. A note does not.
    fn wait(&mut self, msg: Msg) {
        match msg {
            // These two undo whatever was asked for before
            Msg::Run(_) | Msg::Stop => self.waiting.clear(),
            Msg::Queue(machine, _) => {
                self.waiting.retain(|old| !matches!(old, Msg::Queue(m, _) if *m == machine))
            }
            Msg::Realign => self.waiting.retain(|old| !matches!(old, Msg::Realign)),
            _ => return,
        }
        self.waiting.push(msg);
    }

    /// Blinks in quarters while running
    pub fn beat(&self) -> bool {
        self.running && self.half_beat.is_multiple_of(2)
    }

    /// Step to write to when playing live. True if it is still to come
    fn nearest_step(&self, machine: Machine, timing: Timing, tempo: i32) -> Option<(usize, bool)> {
        let m = machine as usize;
        let step = self.step[m].filter(|_| self.running)?;
        let half = Duration::from_secs_f64(timing.beats() * 30.0 / tempo as f64);
        let ahead = self.now.saturating_sub(self.step_since[m]) > half;
        Some(((step + ahead as usize) % timing.steps, ahead))
    }
}

/// Said when a pattern is asked for while another one plays.
pub(super) fn waits(machine: Machine, slot: usize) -> String {
    format!("{}: pattern {} when this one ends.", machine.name(), slot + 1)
}

impl App {
    pub fn connect(&mut self, sound: Box<dyn Sound>) {
        self.playback.sound = Some(sound);
        self.changed();
    }

    /// Call before each frame and before each key. `now` only has to move forward.
    pub fn sync(&mut self, now: Duration) {
        while let Some(remote) = self.playback.sound.as_mut().and_then(|s| s.remote()) {
            self.follow(remote);
        }
        let p = &mut self.playback;
        p.now = now;
        let up_to_date = p.catch_up(self.song);
        let Some(sound) = &mut p.sound else { return };
        sound.read(&mut p.wave);
        let extra = p.wave.len().saturating_sub(SCOPE_LEN);
        p.wave.drain(..extra);
        let patterns = self.decks.map(|d| d.pattern);
        if up_to_date && !p.running && p.cued != Some(patterns) && sound.send(Msg::Cue(patterns)) {
            p.cued = Some(patterns);
        }
        let Some(at) = sound.position().filter(|_| p.running) else {
            // Nothing is heard yet, or no longer
            p.step = [None; 2];
            return;
        };
        let age = sound.step_age();
        p.half_beat = at.half_beat;
        for (m, step) in at.step.into_iter().enumerate() {
            if p.step[m] != Some(step) {
                p.step[m] = Some(step);
                p.step_since[m] = now.saturating_sub(age[m]);
            }
        }
        for (m, deck) in self.decks.iter_mut().enumerate() {
            deck.playing = at.pattern[m];
            if !deck.held {
                deck.pattern = deck.playing;
            }
            let queued = at.queued[m];
            // What was asked for last counts until the engine had time to answer
            if p.asked[m].is_none_or(|asked| asked == queued || asked == Some(at.pattern[m])) {
                p.asked[m] = None;
                deck.queued = queued;
            }
            deck.chain_pos = at.chain_pos[m];
        }
        self.keep_cursors_inside();
    }

    /// What the info line says. A pattern that was waiting and plays by now is no longer news.
    pub fn notice(&self) -> &str {
        let over = self.announced.is_some_and(|(machine, slot)| {
            self.decks[machine as usize].queued != Some(slot) && self.message == waits(machine, slot)
        });
        if over { "" } else { &self.message }
    }

    pub(crate) fn changed(&mut self) {
        self.playback.unsent = true;
    }

    /// Sends the song first if it changed, so the message meets the state on screen.
    pub(super) fn send(&mut self, msg: Msg) {
        let p = &mut self.playback;
        let up_to_date = p.catch_up(self.song);
        if let Some(sound) = &mut p.sound
            && !(up_to_date && sound.send(msg))
        {
            p.wait(msg);
        }
    }

    pub(super) fn queue(&mut self, machine: Machine, pattern: Option<usize>) {
        self.playback.asked[machine as usize] = Some(pattern);
        self.send(Msg::Queue(machine, pattern));
    }

    /// Lets both machines start over together at the next bar, without a break. A pattern that is
    /// cut short counts as ended, so chains move on and queued patterns start.
    pub fn realign(&mut self) {
        if self.playback.running {
            self.send(Msg::Realign);
            self.message = "Both start over at the next bar.".into();
        } else {
            self.message = "Both start together anyway.".into();
        }
    }

    pub(super) fn run_stop(&mut self) {
        self.playback.running = !self.playback.running;
        self.written = None;
        if self.playback.running {
            self.show_start();
            self.send(Msg::Run(self.decks.map(|d| d.pattern)));
            self.message = "Running.".into();
            return;
        }
        self.send(Msg::Stop);
        self.show_stop();
        self.message = "Stopped.".into();
    }

    fn show_start(&mut self) {
        for deck in &mut self.decks {
            deck.playing = deck.pattern;
        }
    }

    /// Stopped, the pattern in view is also the one to start with.
    fn show_stop(&mut self) {
        self.playback.step = [None; 2];
        self.playback.cued = None;
        self.playback.asked = [None; 2];
        for deck in &mut self.decks {
            deck.queued = None;
            deck.held = false;
            deck.chain_pos = 0;
        }
    }

    fn follow(&mut self, remote: Remote) {
        match remote {
            Remote::Started => {
                self.playback.running = true;
                self.show_start();
                self.message = "Started by MIDI.".into();
            }
            Remote::Stopped => {
                self.playback.running = false;
                self.show_stop();
                self.message = "Stopped by MIDI.".into();
            }
            Remote::Tempo(bpm) => {
                let k = &CONTROLS[TEMPO];
                self.song.knobs[TEMPO] = bpm.clamp(k.min, k.max);
                self.changed();
            }
            Remote::SoundLost => {
                self.message = "The sound device is gone. Quit and start again to hear something.".into()
            }
            Remote::ClockLost => self.message = "MIDI clock is gone, keeping the tempo.".into(),
        }
    }

    pub(super) fn hear_step(&mut self) {
        let deck = self.decks[Machine::Bass as usize];
        self.hear(deck.pattern, deck.step);
    }

    pub(super) fn hear(&mut self, pattern: usize, i: usize) {
        let step = self.song.bass[pattern][i];
        if !self.playback.running && step.is_note() {
            let accent = step.accent || self.song.accents_all();
            self.send(Msg::Hold(self.song.locks[pattern][i]));
            self.send(Msg::Audition { semitone: step.semitone(), accent });
        }
    }

    pub(super) fn strike(&mut self, voice: usize) {
        let deck = self.decks[Machine::Drums as usize];
        self.strike_at(voice, deck.pattern, deck.step, None);
    }

    /// Accented if the step is.
    fn strike_at(&mut self, voice: usize, pattern: usize, step: usize, skip: Option<usize>) {
        if voice > 0 {
            let accent = self.song.drums[pattern][0] >> step & 1 == 1;
            self.send(Msg::Strike { voice, accent, skip });
        }
    }

    /// Pattern that plays when the current one ends.
    fn next_pattern(&self, machine: Machine) -> usize {
        let deck = self.decks[machine as usize];
        if self.song.in_track_mode(machine) {
            let chain = self.song.chains[machine as usize].as_slice();
            return chain[(deck.chain_pos + 1) % chain.len()] as usize;
        }
        deck.queued.unwrap_or(deck.playing)
    }

    /// Pattern and step that something played by hand belongs to, and if it is still to come.
    fn place(&self, machine: Machine) -> Option<(usize, usize, bool)> {
        if !self.plays_along(machine) {
            return None;
        }
        let playing = self.sounding(machine);
        let timing = self.song.timing[machine as usize][playing];
        let (step, ahead) = self.playback.nearest_step(machine, timing, self.song.knobs[TEMPO])?;
        // Just before the end it belongs to the first step of what comes next
        let pattern = if ahead && step == 0 { self.next_pattern(machine) } else { playing };
        Some((pattern, step, ahead))
    }

    /// Writes a bassline step in time with what plays. False if nothing plays along.
    pub(super) fn record_step(&mut self, new: Step) -> bool {
        let Some((pattern, step, ahead)) = self.place(Machine::Bass) else { return false };
        self.save();
        self.song.bass[pattern][step] = new;
        self.decks[Machine::Bass as usize].step = step;
        self.written = Some((pattern, step));
        if new.is_note() {
            self.send(Msg::Audition { semitone: new.semitone(), accent: self.song.accents_all() });
            if ahead {
                self.send(Msg::Played(step));
            }
        }
        true
    }

    /// Plays a voice by hand. While running it is also written to the nearest step.
    pub(super) fn tap(&mut self, voice: usize) {
        self.voice = voice;
        let Some((pattern, step, ahead)) = self.place(Machine::Drums) else {
            if self.playback.running {
                self.message = "Not recorded while the pattern is held. F follows again.".into();
            }
            self.strike(voice);
            return;
        };
        self.save();
        self.song.drums[pattern][voice] |= 1 << step;
        self.decks[Machine::Drums as usize].step = step;
        self.strike_at(voice, pattern, step, ahead.then_some(step));
    }

    /// Mutes the machine in the background. If the one in front is silent, it comes back first.
    pub(super) fn mute_other(&mut self) {
        let silent = self.song.machine_muted[self.machine as usize];
        let target = if silent { self.machine } else { self.machine.other() };
        let muted = &mut self.song.machine_muted[target as usize];
        *muted = !*muted;
        self.message = format!("{} {}.", target.name(), if *muted { "muted" } else { "back in" });
        self.changed();
    }

    pub fn is_writing(&self) -> bool {
        self.mode == Mode::Write
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Engine;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// An engine behind a buffer that can be full.
    struct Card {
        engine: Engine,
        full: bool,
    }

    struct Wire(Rc<RefCell<Card>>);

    impl Sound for Wire {
        fn send(&mut self, msg: Msg) -> bool {
            let mut card = self.0.borrow_mut();
            if !card.full {
                card.engine.handle(msg);
            }
            !card.full
        }

        fn position(&self) -> Option<Position> {
            None
        }

        fn read(&mut self, _: &mut Vec<f32>) {}
    }

    fn wired() -> (App, Rc<RefCell<Card>>) {
        let song = Song::default();
        let card = Rc::new(RefCell::new(Card { engine: Engine::new(48000.0, song), full: false }));
        let mut app = App::new(song, 1);
        app.connect(Box::new(Wire(card.clone())));
        (app, card)
    }

    fn plays(card: &RefCell<Card>) -> bool {
        let mut card = card.borrow_mut();
        card.engine.tick();
        card.engine.step[0].is_some()
    }

    /// Stays on one step that it reached a while before anybody looked.
    struct Late(Duration);

    impl Sound for Late {
        fn send(&mut self, _: Msg) -> bool {
            true
        }

        fn position(&self) -> Option<Position> {
            Some(Position {
                step: [4; 2],
                half_beat: 0,
                pattern: [0; 2],
                queued: [None; 2],
                chain_pos: [0; 2],
            })
        }

        fn step_age(&self) -> [Duration; 2] {
            [self.0; 2]
        }

        fn read(&mut self, _: &mut Vec<f32>) {}
    }

    #[test]
    fn a_step_counts_from_when_it_began_and_not_from_when_it_was_seen() {
        let ms = Duration::from_millis;
        // At 128 beats per minute the middle of a step is after 58.6 ms
        for (age, nearest) in [(ms(0), (4, false)), (ms(40), (5, true))] {
            let mut app = App::new(Song::default(), 1);
            app.song.knobs[TEMPO] = 128;
            app.connect(Box::new(Late(age)));
            app.run_stop();
            app.sync(ms(100));
            app.sync(ms(120));
            let timing = app.song.timing[1][0];
            assert_eq!(app.playback.nearest_step(Machine::Drums, timing, 128), Some(nearest));
        }
    }

    #[test]
    fn the_running_light_is_off_until_something_is_heard() {
        let (mut app, _card) = wired();
        app.playback.step = [Some(3); 2];
        app.run_stop();
        app.sync(Duration::ZERO);
        assert_eq!(app.playback.step, [None; 2]);
    }

    #[test]
    fn a_stop_gets_through_after_the_buffer_was_full() {
        let (mut app, card) = wired();
        app.run_stop();
        assert!(plays(&card));
        card.borrow_mut().full = true;
        app.queue(Machine::Bass, Some(3));
        app.run_stop();
        app.sync(Duration::ZERO);
        assert!(plays(&card));
        card.borrow_mut().full = false;
        app.sync(Duration::ZERO);
        assert!(!plays(&card));
        assert!(app.playback.waiting.is_empty());
    }

    #[test]
    fn what_waits_stays_in_order_and_does_not_pile_up() {
        let (mut app, card) = wired();
        card.borrow_mut().full = true;
        for i in 0..50 {
            app.run_stop();
            app.queue(Machine::Drums, Some(i % 8));
            app.strike(1);
        }
        app.run_stop();
        app.queue(Machine::Bass, Some(2));
        app.queue(Machine::Bass, Some(4));
        app.realign();
        app.realign();
        assert_eq!(app.playback.waiting.len(), 3);
        card.borrow_mut().full = false;
        app.sync(Duration::ZERO);
        assert!(plays(&card));
        assert_eq!(card.borrow().engine.pattern, [4, 0]);
    }
}
