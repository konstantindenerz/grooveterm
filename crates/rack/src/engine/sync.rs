//! Clock pulses out, clock pulses in, and the events other devices may want to hear about.

/// What the sequencer did, for devices that play along.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Start,
    Stop,
    Clock,
    /// With `slide` the note before is still held
    Note {
        semitone: i32,
        accent: bool,
        slide: bool,
    },
    NoteOff,
    Drum {
        voice: usize,
        accent: bool,
    },
}

const OUTBOX: usize = 32;

/// Keeps events until the host picks them up. If nobody does, new ones are dropped.
pub struct Outbox {
    events: [Event; OUTBOX],
    len: usize,
}

impl Outbox {
    pub fn new() -> Self {
        Outbox { events: [Event::Clock; OUTBOX], len: 0 }
    }

    pub fn push(&mut self, event: Event) {
        if self.len < OUTBOX {
            self.events[self.len] = event;
            self.len += 1;
        }
    }

    pub fn drain(&mut self) -> impl Iterator<Item = Event> + '_ {
        let len = std::mem::take(&mut self.len);
        self.events[..len].iter().copied()
    }
}

/// Share of the phase error that is made up for within one pulse, and its limit
const PULL: f64 = 0.1;
const MAX_PULL: f64 = 0.08;
/// Pulses the smoothed arrival times are based on
const MEMORY: f64 = 40.0;
const SETTLED: f64 = 12.0;
/// A pulse this far off, in pulses, does not belong to the tempo so far
const OUTLIER: f64 = 0.35;
/// A pulse that came this much later after the one before than the tempo says may belong to a
/// slower tempo
const SLOWER: f64 = 0.125;
/// Pulses for which a pulse counted as lost stays in doubt
const DOUBT: u32 = 8;

/// Smooths the arrival times of an outside clock by fitting a straight line through the latest
/// pulses, one pulse at a time. Times are in samples.
pub struct Follower {
    rate: f64,
    now: f64,
    last: Option<f64>,
    expected: f64,
    /// Samples between two pulses, zero until two have arrived
    period: f64,
    pulses: u32,
    outliers: u32,
    /// Pulses in the fit
    seen: f64,
    /// The period when the fit was last good enough to tell the tempo, or zero
    settled: f64,
    /// Pulses counted here minus pulses counted by the sequencer
    offset: Option<f64>,
    pull: f64,
    /// The next pulse is the first one after a start
    fresh: bool,
    /// Pulses counted as lost that may turn out to be a slower tempo, and for how many more pulses
    doubted: u32,
    doubt: u32,
}

impl Follower {
    pub fn new(rate: f64) -> Self {
        Follower {
            rate,
            now: 0.0,
            last: None,
            expected: 0.0,
            period: 0.0,
            pulses: 0,
            outliers: 0,
            seen: 0.0,
            settled: 0.0,
            offset: None,
            pull: 0.0,
            fresh: false,
            doubted: 0,
            doubt: 0,
        }
    }

    pub fn tick(&mut self) {
        self.now += 1.0;
        // Without a clock the sequencer goes on at its own tempo
        if self.last.is_some_and(|last| self.now - last > (8.0 * self.period).max(0.4 * self.rate)) {
            self.last = None;
            self.period = 0.0;
            self.settled = 0.0;
            self.doubt = 0;
            self.offset = None;
            self.pull = 0.0;
        }
    }

    pub fn is_locked(&self) -> bool {
        self.last.is_some() && self.period > 0.0
    }

    /// `None` as long as the first few pulses only allow a guess. After a jump it is the tempo
    /// before until the new one is more than a guess.
    pub fn bpm(&self) -> Option<f64> {
        (self.is_locked() && self.settled > 0.0).then_some(60.0 * self.rate / (24.0 * self.settled))
    }

    /// The sequencer started on this pulse or somewhere else, so both have to be lined up again.
    pub fn realign(&mut self, on_pulse: bool) {
        self.offset = on_pulse.then_some(self.pulses as f64);
        self.pull = 0.0;
    }

    /// The next pulse starts the sequencer. Many devices send none while they are stopped, so it
    /// may come at any time.
    pub fn expect_start(&mut self) {
        self.fresh = true;
    }

    /// A pulse arrived `ago` samples before now, `sequencer` pulses after the start of the pattern.
    pub fn pulse(&mut self, ago: f64, sequencer: Option<f64>) {
        let at = self.now - ago;
        self.pulses = self.pulses.wrapping_add(1);
        let fresh = std::mem::take(&mut self.fresh);
        let in_doubt = self.doubt > 0;
        self.doubt = self.doubt.saturating_sub(1);
        let Some(last) = self.last.replace(at) else {
            return;
        };
        if self.period == 0.0 {
            self.restart(at, at - last);
            return;
        }
        let mut error = at - self.expected;
        if error.abs() > OUTLIER * self.period {
            if fresh {
                // The clock paused. The tempo still holds, the pulses are timed from this one
                self.expected = at + self.period;
                self.outliers = 0;
                return;
            }
            // One pulse alone may just be late. The next one tells
            self.outliers += 1;
            if self.outliers == 1 {
                self.expected += self.period;
                return;
            }
            let lost = (error / self.period).round();
            let same_tempo = (at - last - self.period).abs() <= OUTLIER * self.period;
            // A clock that slows down by a fifth to a third looks like one that loses a pulse every
            // few pulses
            let slower = at - last - self.period > SLOWER * self.period;
            if !same_tempo
                || lost < 1.0
                || (error - lost * self.period).abs() > OUTLIER * self.period
                || slower && in_doubt
            {
                // What was counted as lost on the way to the new tempo was not
                if in_doubt {
                    self.pulses = self.pulses.wrapping_sub(self.doubted);
                }
                self.doubt = 0;
                self.restart(at, at - last);
                return;
            }
            self.pulses += lost as u32;
            self.expected += lost * self.period;
            error = at - self.expected;
            if slower {
                self.doubt = DOUBT;
            }
            self.doubted = if self.doubt == 0 { 0 } else { self.doubted * in_doubt as u32 + lost as u32 };
        }
        self.outliers = 0;
        // Weights of a least squares fit that grows until it spans the memory
        self.seen = (self.seen + 1.0).min(MEMORY);
        let n = self.seen;
        let smooth = self.expected + 2.0 * (2.0 * n - 1.0) / (n * (n + 1.0)) * error;
        self.period += 6.0 / (n * (n + 1.0)) * error;
        self.expected = smooth + self.period;
        if self.seen >= SETTLED {
            self.settled = self.period;
        }

        if let Some(own) = sequencer {
            let own = own - (self.now - smooth) / self.period;
            let offset = *self.offset.get_or_insert((self.pulses as f64 - own).round());
            self.pull = ((self.pulses as f64 - offset - own) * PULL).clamp(-MAX_PULL, MAX_PULL);
        }
    }

    fn restart(&mut self, at: f64, period: f64) {
        // 20 to 300 beats per minute
        let limits = [300.0, 20.0].map(|bpm| 60.0 * self.rate / (24.0 * bpm));
        self.period = if (limits[0]..=limits[1]).contains(&period) { period } else { 0.0 };
        if self.period == 0.0 {
            self.settled = 0.0;
        }
        self.expected = at + self.period;
        self.seen = 2.0;
        self.outliers = 0;
    }

    /// How fast the sequencer has to run to keep up if it is set to `tempo`.
    pub fn speed(&self, tempo: f64) -> f64 {
        if self.period == 0.0 {
            return 1.0;
        }
        let own_period = 60.0 * self.rate / (24.0 * tempo);
        own_period / self.period * (1.0 + self.pull)
    }
}

#[cfg(test)]
mod tests {
    use crate::controls::{SHUFFLE, TEMPO};
    use crate::engine::{Engine, Event, Msg};
    use crate::song::Song;

    const RATE: f64 = 48000.0;
    /// Samples per audio callback
    const BLOCK: usize = 512;

    fn engine(tempo: i32, shuffle: i32) -> Engine {
        let mut song = Song::default();
        song.knobs[TEMPO] = tempo;
        song.knobs[SHUFFLE] = shuffle;
        Engine::new(RATE, song)
    }

    fn clocks(e: &mut Engine, samples: usize) -> Vec<usize> {
        let mut found = vec![];
        for i in 0..samples {
            e.tick();
            if e.events().any(|event| event == Event::Clock) {
                found.push(i);
            }
        }
        found
    }

    /// Feeds an outside clock with uneven arrival times, in blocks like an audio callback.
    /// Returns when each step started.
    fn follow(e: &mut Engine, pulses: &[f64], samples: usize) -> Vec<(usize, usize)> {
        let mut pulses = pulses.iter().peekable();
        let mut steps = vec![];
        for i in 0..samples {
            if i % BLOCK == 0 {
                while let Some(at) = pulses.next_if(|at| **at <= i as f64) {
                    e.pulse(i as f64 - at);
                }
            }
            let before = e.step[0];
            e.tick();
            if let Some(step) = e.step[0].filter(|_| e.step[0] != before) {
                steps.push((step, i));
            }
        }
        steps
    }

    fn uneven(i: usize) -> f64 {
        ((i * 7919) % 97) as f64 / 97.0 - 0.5
    }

    #[test]
    fn the_clock_is_even_below_shuffled_steps() {
        let mut e = engine(120, 50);
        e.handle(Msg::Run([0, 0]));
        let found = clocks(&mut e, RATE as usize * 2);
        assert_eq!(found.len(), 96);
        for (i, at) in found.iter().enumerate() {
            assert!((*at as i32 - i as i32 * 1000).abs() <= 1, "pulse {i} at {at}");
        }
    }

    #[test]
    fn no_pulse_is_lost_when_the_tempo_moves() {
        let mut e = engine(120, 30);
        e.handle(Msg::Run([0, 0]));
        let (mut pulses, mut bars) = (0, 0);
        for i in 0..RATE as usize * 20 {
            if i % 1500 == 0 {
                let mut song = Song::default();
                song.knobs[TEMPO] = 60 + (i / 1500 * 37 % 170) as i32;
                e.handle(Msg::Song(song));
            }
            let before = e.step[0];
            e.tick();
            if e.step[0] == Some(0) && before != Some(0) {
                assert_eq!(pulses, bars * 96);
                bars += 1;
            }
            pulses += e.events().filter(|event| *event == Event::Clock).count();
        }
        assert!(bars > 5);
    }

    #[test]
    fn follows_an_uneven_clock() {
        // 140 BPM with up to 2 ms of error, while the knob says 100
        let period = 60.0 * RATE / (24.0 * 140.0);
        let pulses: Vec<_> = (0..1200).map(|i| 3000.0 + i as f64 * period + uneven(i) * 192.0).collect();
        let mut e = engine(100, 0);
        e.handle(Msg::Arm { from_start: true });
        let steps = follow(&mut e, &pulses, RATE as usize * 20);
        assert!((e.outside_bpm().unwrap() - 140.0).abs() < 0.5);
        for (i, (_, at)) in steps.iter().enumerate().skip(16) {
            let ideal = 3000.0 + i as f64 * 6.0 * period;
            assert!((*at as f64 - ideal).abs() < 96.0, "step {i} at {at}, not {ideal}");
        }
    }

    #[test]
    fn follows_a_tempo_change_without_losing_its_place() {
        let mut at = 0.0;
        let pulses: Vec<_> = (0..1500)
            .map(|i| {
                at += 60.0 * RATE / (24.0 * if i < 600 { 120.0 } else { 150.0 });
                at
            })
            .collect();
        let mut e = engine(120, 0);
        e.handle(Msg::Arm { from_start: true });
        let steps = follow(&mut e, &pulses, at as usize);
        for (i, (_, at)) in steps.iter().enumerate().skip(120) {
            assert!((*at as f64 - pulses[i * 6]).abs() < 96.0, "step {i}");
        }
    }

    #[test]
    fn a_lost_pulse_does_not_shift_the_pattern() {
        let mut pulses: Vec<_> = (0..960).map(|i| i as f64 * 1000.0).collect();
        pulses.remove(400);
        let mut e = engine(120, 0);
        e.handle(Msg::Arm { from_start: true });
        let steps = follow(&mut e, &pulses, 950_000);
        for (i, (_, at)) in steps.iter().enumerate().skip(16) {
            assert!((*at as f64 - i as f64 * 6000.0).abs() < 96.0, "step {i} at {at}");
        }
    }

    #[test]
    fn a_late_pulse_does_not_shift_the_pattern() {
        for late in [288.0, 384.0, 480.0, 600.0, 900.0] {
            let mut pulses: Vec<_> = (0..960).map(|i| i as f64 * 1000.0).collect();
            pulses[400] += late;
            let mut e = engine(120, 0);
            e.handle(Msg::Arm { from_start: true });
            let steps = follow(&mut e, &pulses, 950_000);
            for (i, (_, at)) in steps.iter().enumerate().skip(100) {
                assert!((*at as f64 - i as f64 * 6000.0).abs() < 96.0, "late by {late}: step {i} at {at}");
            }
        }
    }

    #[test]
    fn goes_on_at_its_own_tempo_when_the_clock_stops() {
        let pulses: Vec<_> = (0..200).map(|i| i as f64 * 1000.0).collect();
        let mut e = engine(60, 0);
        e.handle(Msg::Arm { from_start: true });
        let steps = follow(&mut e, &pulses, RATE as usize * 8);
        assert_eq!(e.outside_bpm(), None);
        let [.., (_, a), (_, b)] = steps[..] else { panic!() };
        assert_eq!(b - a, 12000);
    }

    #[test]
    fn continue_goes_on_where_it_stopped() {
        let mut e = engine(120, 0);
        e.handle(Msg::Arm { from_start: true });
        let pulses: Vec<_> = (0..60).map(|i| i as f64 * 1000.0).collect();
        let steps = follow(&mut e, &pulses, 60_000);
        assert_eq!(steps.last().unwrap().0, 9);
        e.handle(Msg::Stop);
        e.handle(Msg::Arm { from_start: false });
        let steps = follow(&mut e, &pulses, 60_000);
        assert_eq!(steps[0].0, 10);
    }

    /// A master that sends no clock while it is stopped: stop, a pause of `gap` samples after the
    /// last pulse, then start or continue with a pulse every `period` samples that is up to half of
    /// `wobble` off. Returns how many pulses after the first new one each step from then on began,
    /// less the six pulses of a step.
    fn restart_after(gap: f64, from_start: bool, wobble: f64, period: f64) -> Vec<f64> {
        let resume = 71_000.0 + gap;
        let before = (0..72).map(|i| i as f64 * 1000.0 + uneven(i) * wobble);
        let after = (0..200).map(|i| resume + i as f64 * period + uneven(i + 72) * wobble);
        let pulses: Vec<_> = before.chain(after).collect();
        let mut pulses = pulses.iter().peekable();
        let mut e = engine(120, 0);
        e.handle(Msg::Arm { from_start: true });
        let mut late = vec![];
        for i in 0..(resume + 190.0 * period) as usize {
            if i % BLOCK == 0 {
                while let Some(at) = pulses.next_if(|at| **at <= i as f64) {
                    e.pulse(i as f64 - at);
                }
            }
            if i == 139 * BLOCK {
                e.handle(Msg::Stop);
                e.handle(Msg::Arm { from_start });
            }
            let before = e.step[0];
            e.tick();
            if i as f64 >= resume - wobble && e.step[0].is_some() && e.step[0] != before {
                late.push((i as f64 - resume) / period - late.len() as f64 * 6.0);
            }
        }
        assert!(late.len() > 30);
        late
    }

    /// The first one is no pause at all: the clock ran on. After the last one the tempo is forgotten
    const PAUSES: [f64; 8] = [1000.0, 1300.0, 2300.0, 5300.0, 10_300.0, 15_200.0, 18_900.0, 25_000.0];

    #[test]
    fn a_start_after_a_pause_of_the_clock_is_on_the_pulse() {
        let even = PAUSES.map(|gap| (gap, 0.0, 1000.0));
        // With up to 2 ms of error, and at 150 BPM from the start on
        let more = [
            (2300.0, 192.0, 1000.0),
            (18_900.0, 192.0, 1000.0),
            (2300.0, 0.0, 800.0),
            (18_900.0, 0.0, 800.0),
        ];
        for (gap, wobble, period) in even.into_iter().chain(more) {
            let late = restart_after(gap, true, wobble, period);
            let told = format!("pause of {gap}, {wobble} off, every {period}");
            // A pulse is only known when its block is over. The pattern catches up from there
            assert!(late[0].abs() < 1.1, "{told}: the first step is {} pulses late", late[0]);
            for (i, late) in late.iter().enumerate().skip(16) {
                assert!(late.abs() < 0.1, "{told}: step {i} is {late} pulses late");
            }
        }
    }

    #[test]
    fn a_continue_after_a_pause_of_the_clock_is_on_the_pulse() {
        let even = PAUSES.map(|gap| (gap, 0.0));
        for (gap, wobble) in even.into_iter().chain([(2300.0, 192.0), (18_900.0, 192.0)]) {
            // It stopped five pulses into a step, so the next one is one pulse away
            let late = restart_after(gap, false, wobble, 1000.0);
            for (i, late) in late.iter().enumerate().skip(16) {
                assert!(
                    (late - 1.0).abs() < 0.1,
                    "pause of {gap}, {wobble} off: step {i} is {late} pulses late"
                );
            }
        }
    }

    #[test]
    fn the_tempo_stays_known_while_a_new_one_settles() {
        let mut at = 0.0;
        let pulses: Vec<_> = (0..1200)
            .map(|i| {
                at += 60.0 * RATE / (24.0 * if i < 600 { 120.0 } else { 150.0 });
                at
            })
            .collect();
        let mut pulses = pulses.iter().peekable();
        let mut e = engine(120, 0);
        e.handle(Msg::Arm { from_start: true });
        let mut told = vec![];
        for i in 0..at as usize {
            if i % BLOCK == 0 {
                while let Some(at) = pulses.next_if(|at| **at <= i as f64) {
                    e.pulse(i as f64 - at);
                }
                let bpm = e.outside_bpm().map(|bpm| bpm.round() as i32);
                if told.last() != Some(&bpm) {
                    told.push(bpm);
                }
            }
            e.tick();
        }
        assert_eq!(told.first(), Some(&None));
        assert!(told[1..].iter().all(|bpm| bpm.is_some_and(|bpm| (120..=150).contains(&bpm))), "{told:?}");
        assert_eq!(told.last(), Some(&Some(150)));
    }

    /// The clock jumps from one tempo to another after 200 pulses, with pulses up to half of
    /// `wobble` off. Returns how many pulses later the new tempo is told for good, and how far the
    /// steps are from their pulses at most from four beats after the jump on, in samples.
    fn jump(from: f64, to: f64, wobble: f64) -> (Option<usize>, f64) {
        let mut at = 0.0;
        let pulses: Vec<_> = (0..400)
            .map(|i| {
                at += 60.0 * RATE / (24.0 * if i < 200 { from } else { to });
                at + uneven(i) * wobble
            })
            .collect();
        let mut e = engine(120, 0);
        e.handle(Msg::Arm { from_start: true });
        let mut arriving = pulses.iter().enumerate().peekable();
        let (mut steps, mut told) = (vec![], None);
        for i in 0..at as usize {
            if i % BLOCK == 0 {
                while let Some((n, at)) = arriving.next_if(|(_, at)| **at <= i as f64) {
                    e.pulse(i as f64 - at);
                    let right = e.outside_bpm().is_some_and(|bpm| (bpm - to).abs() < 0.7);
                    told = if right { told.or(Some(n.saturating_sub(200))) } else { None };
                }
            }
            let before = e.step[0];
            e.tick();
            if e.step[0].is_some() && e.step[0] != before {
                steps.push(i as f64);
            }
        }
        let late =
            steps.iter().zip(pulses.iter().step_by(6)).skip(50).map(|(step, pulse)| (step - pulse).abs());
        (told, late.fold(0.0, f64::max))
    }

    #[test]
    fn follows_a_sudden_slowdown() {
        let jumps =
            [(120.0, 96.0), (120.0, 90.0), (150.0, 120.0), (120.0, 100.0), (120.0, 85.0), (140.0, 110.0)];
        for (from, to) in jumps {
            for wobble in [0.0, 96.0] {
                let (told, late) = jump(from, to, wobble);
                let case = format!("{from} to {to} BPM, {wobble} off");
                assert!(told.is_some_and(|pulses| pulses <= 48), "{case}: told after {told:?} pulses");
                assert!(late < 96.0, "{case}: a step is {late} samples from its pulse");
            }
        }
    }

    #[test]
    fn lost_pulses_close_together_do_not_shift_the_pattern() {
        // Two in a row, two with a few between them, and every third while the pulses are 2 ms off
        let two = [[200, 201], [200, 203], [200, 204], [200, 206], [200, 209]];
        let cases = two.iter().flat_map(|lost| [(&lost[..], 0.0), (&lost[..], 96.0)]);
        for (lost, wobble) in cases.chain([(&[200, 203, 206, 209][..], 192.0)]) {
            let mut pulses: Vec<_> = (0..400).map(|i| i as f64 * 1000.0 + uneven(i) * wobble).collect();
            lost.iter().rev().for_each(|i| _ = pulses.remove(*i));
            let mut e = engine(120, 0);
            e.handle(Msg::Arm { from_start: true });
            let steps = follow(&mut e, &pulses, 390_000);
            assert!(steps.len() > 60);
            for (i, (_, at)) in steps.iter().enumerate().skip(16) {
                assert!(
                    (*at as f64 - i as f64 * 6000.0).abs() < 96.0,
                    "{lost:?}, {wobble} off: step {i} at {at}"
                );
            }
        }
    }
}
