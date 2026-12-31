//! Connects the engine to the sound card. Messages go in and samples come out through ring buffers.

use crate::midi::{Incoming, Links};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, ErrorKind, FromSample, I24, Sample, SampleFormat, SizedSample, StreamConfig};
use rack::{Engine, Msg, Position, Remote, Song, Sound};
use rtrb::{Consumer, Producer, RingBuffer};
use std::cell::RefCell;
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// Where the sequencer is from a moment on, `None` while stopped.
type Entry = (Instant, Option<Position>);

/// Positions that fit into the log. A full one only means that nobody looks.
const LOG: usize = 256;

/// Follows the sequencer by ear. The callback is ahead of the speakers by the latency of the sound
/// device, so it notes each position with the time it will be heard, and this end takes them out as
/// their time comes.
struct Heard {
    log: Consumer<Entry>,
    position: Option<Position>,
    /// When each machine reached its step
    since: [Instant; 2],
}

impl Heard {
    fn new(log: Consumer<Entry>) -> Self {
        Heard { log, position: None, since: [Instant::now(); 2] }
    }

    fn at(&mut self, now: Instant) -> Option<Position> {
        while self.log.peek().is_ok_and(|(at, _)| *at <= now) {
            let Ok((at, position)) = self.log.pop() else { break };
            for m in 0..2 {
                let step = |p: &Option<Position>| p.as_ref().map(|p| p.step[m]);
                if step(&position) != step(&self.position) {
                    self.since[m] = at;
                }
            }
            self.position = position;
        }
        self.position.clone()
    }

    fn step_age(&self, now: Instant) -> [Duration; 2] {
        self.since.map(|at| now.saturating_duration_since(at))
    }
}

fn position(engine: &Engine) -> Option<Position> {
    let (bass, drums) = engine.step[0].zip(engine.step[1])?;
    Some(Position {
        step: [bass, drums],
        half_beat: (engine.beat * 2.0) as usize,
        pattern: engine.pattern,
        queued: engine.queued,
        chain_pos: engine.chain_pos,
    })
}

#[derive(Default)]
pub struct Settings {
    /// Number in the list, name or part of the name. The one of the system if not given
    pub device: Option<String>,
    /// Frames in a block, up to the device if not given
    pub buffer: Option<u32>,
}

pub fn list() -> Result<(), Box<dyn Error>> {
    println!("Sound devices, for --audio-device");
    for (i, device) in cpal::default_host().output_devices()?.enumerate() {
        println!("  {}  {}", i + 1, name(&device).unwrap_or_else(|e| e.to_string()));
    }
    Ok(())
}

fn name(device: &cpal::Device) -> Result<String, cpal::Error> {
    Ok(device.description()?.name().to_string())
}

/// Finds an output by its number in the list, its name or a part of its name, like a MIDI port.
fn find(host: &cpal::Host, wanted: &str) -> Result<cpal::Device, Box<dyn Error>> {
    let mut devices: Vec<_> = host.output_devices()?.collect();
    let names: Vec<_> = devices.iter().map(|d| name(d).unwrap_or_default().to_lowercase()).collect();
    Ok(devices.swap_remove(pick(&names, &wanted.to_lowercase())?))
}

fn pick(names: &[String], wanted: &str) -> Result<usize, String> {
    if let Some(i) = names.iter().position(|n| n == wanted) {
        return Ok(i);
    }
    if let Some(i) = wanted.parse().ok().filter(|n| (1..=names.len()).contains(n)) {
        return Ok(i - 1);
    }
    let mut found = (0..names.len()).filter(|i| names[*i].contains(wanted));
    match (found.next(), found.next()) {
        (Some(i), None) => Ok(i),
        (None, _) => Err(format!("no sound device {wanted:?}, see --midi-list")),
        _ => Err(format!("more than one sound device matches {wanted:?}, see --midi-list")),
    }
}

pub struct Audio {
    messages: Producer<Msg>,
    samples: Consumer<f32>,
    remotes: Consumer<Remote>,
    heard: RefCell<Heard>,
    lost: Arc<AtomicBool>,
    _stream: cpal::Stream,
}

impl Audio {
    /// The device of the system with its own buffer, as the loopback tests of MIDI need it.
    #[cfg(all(test, unix))]
    pub fn start(song: Song, midi: Links) -> Result<Self, Box<dyn Error>> {
        Self::open(song, midi, &Settings::default()).map(|(audio, _)| audio)
    }

    /// Also returns why the device plays with a buffer of its own, if it refused the one asked for.
    pub fn open(
        song: Song,
        midi: Links,
        settings: &Settings,
    ) -> Result<(Self, Option<String>), Box<dyn Error>> {
        let host = cpal::default_host();
        let device = match &settings.device {
            Some(wanted) => find(&host, wanted)?,
            None => host.default_output_device().ok_or("no output device")?,
        };
        let supported = device.default_output_config()?;
        let format = supported.sample_format();
        let mut config = supported.config();
        let mut refused = None;
        if let Some(frames) = settings.buffer {
            config.buffer_size = BufferSize::Fixed(frames);
            // Asked with a stream that never plays, since a refused one would take the player along
            let silent = |_: &mut cpal::Data, _: &cpal::OutputCallbackInfo| {};
            if let Err(e) = device.build_output_stream_raw(config, format, silent, |_| {}, None) {
                config.buffer_size = BufferSize::Default;
                refused = Some(e.to_string());
            }
        }
        let channels = config.channels as usize;

        let rate = config.sample_rate as f64;

        let (messages, inbox) = RingBuffer::new(64);
        let (tell, remotes) = RingBuffer::new(64);
        let (scope, samples) = RingBuffer::new(8192);
        let (log, heard) = RingBuffer::new(LOG);
        let lost = Arc::new(AtomicBool::new(false));
        let player = Player {
            engine: Engine::new(rate, song),
            rate,
            channels,
            inbox,
            midi,
            tell,
            scope,
            log,
            logged: None,
            timeline: Timeline::default(),
            outside_bpm: None,
        };
        let open = |build: Build| build(&device, config, player, lost.clone());
        // A sound card without a sound server may take nothing but whole numbers
        let stream = match format {
            SampleFormat::F32 => open(stream::<f32>),
            SampleFormat::F64 => open(stream::<f64>),
            SampleFormat::I8 => open(stream::<i8>),
            SampleFormat::I16 => open(stream::<i16>),
            SampleFormat::I24 => open(stream::<I24>),
            SampleFormat::I32 => open(stream::<i32>),
            SampleFormat::I64 => open(stream::<i64>),
            SampleFormat::U8 => open(stream::<u8>),
            SampleFormat::U16 => open(stream::<u16>),
            SampleFormat::U32 => open(stream::<u32>),
            SampleFormat::U64 => open(stream::<u64>),
            other => return Err(format!("the sound device wants samples as {other}").into()),
        }?;
        stream.play()?;
        let heard = RefCell::new(Heard::new(heard));
        Ok((Audio { messages, samples, remotes, heard, lost, _stream: stream }, refused))
    }
}

type Build = fn(&cpal::Device, StreamConfig, Player, Arc<AtomicBool>) -> Result<cpal::Stream, cpal::Error>;

/// Builds the stream for the kind of samples the device takes.
fn stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    mut player: Player,
    lost: Arc<AtomicBool>,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let fill = move |out: &mut [T], info: &cpal::OutputCallbackInfo| {
        let at = info.timestamp();
        player.fill(out, Instant::now(), at.playback.duration_since(at.callback));
    };
    let failed = move |e: cpal::Error| {
        if ends_the_sound(e.kind()) {
            lost.store(true, Relaxed);
        }
    };
    device.build_output_stream(config, fill, failed, None)
}

/// Dropouts pass. After a change of the default device the system plays on through the new one.
fn ends_the_sound(kind: ErrorKind) -> bool {
    !matches!(kind, ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied)
}

/// What the audio callback owns.
struct Player {
    engine: Engine,
    rate: f64,
    channels: usize,
    inbox: Consumer<Msg>,
    midi: Links,
    tell: Producer<Remote>,
    scope: Producer<f32>,
    log: Producer<Entry>,
    /// The latest position in the log
    logged: Option<Position>,
    timeline: Timeline,
    outside_bpm: Option<f64>,
}

impl Player {
    /// `latency` is the time from the start of the callback until its first sample is heard.
    fn fill<T: Sample + FromSample<f32>>(&mut self, out: &mut [T], now: Instant, latency: Duration) {
        let frames = out.len() / self.channels;
        let block = Duration::from_secs_f64(frames as f64 / self.rate);
        let start = self.timeline.next(now, block);
        while let Ok(msg) = self.inbox.pop() {
            self.engine.handle(msg);
        }
        for (i, frame) in out.chunks_mut(self.channels).enumerate() {
            let sample = start + Duration::from_secs_f64(i as f64 / self.rate);
            let heard = sample + latency;
            self.listen(sample, heard, block);
            let y = self.engine.tick();
            frame.fill(T::from_sample(y));
            let position = position(&self.engine);
            // A full log is tried again with the next sample
            if position != self.logged && self.log.push((heard, position.clone())).is_ok() {
                self.logged = position;
            }
            // A full buffer only means the display is behind
            let _ = self.scope.push(y);
            if let Some(queue) = &mut self.midi.output {
                for event in self.engine.events() {
                    let _ = queue.push((heard, event));
                }
            }
        }
        if let Some(remote) = tempo_change(&mut self.outside_bpm, self.engine.outside_bpm()) {
            let _ = self.tell.push(remote);
        }
    }

    /// Takes the MIDI messages that belong to this sample. All of them wait for one block after
    /// they arrived. Without that, those of a whole block would start together.
    fn listen(&mut self, sample: Instant, heard: Instant, block: Duration) {
        let Some(queue) = &mut self.midi.input else { return };
        while queue.peek().is_ok_and(|(at, _)| *at + block <= sample) {
            let Ok((at, message)) = queue.pop() else { return };
            let ago = heard.saturating_duration_since(at).as_secs_f64() * self.rate;
            if let Some(remote) = receive(&mut self.engine, message, ago) {
                let _ = self.tell.push(remote);
            }
        }
    }
}

/// The callback runs a little early or late, the sound card does not. Evens out the start of each block.
#[derive(Default)]
struct Timeline(Option<Instant>);

impl Timeline {
    fn next(&mut self, now: Instant, block: Duration) -> Instant {
        let start = match self.0 {
            Some(expected) => {
                let late = now.saturating_duration_since(expected).as_secs_f64();
                let early = expected.saturating_duration_since(now).as_secs_f64();
                // Far off means there was a break
                if late.max(early) > 0.05 {
                    now
                } else if late > 0.0 {
                    expected + Duration::from_secs_f64(late * 0.02)
                } else {
                    expected - Duration::from_secs_f64(early * 0.02)
                }
            }
            None => now,
        };
        self.0 = Some(start + block);
        start
    }
}

fn receive(engine: &mut Engine, message: Incoming, ago: f64) -> Option<Remote> {
    match message {
        Incoming::Pulse => return engine.pulse(ago).then_some(Remote::Started),
        Incoming::Start => engine.handle(Msg::Arm { from_start: true }),
        Incoming::Continue => engine.handle(Msg::Arm { from_start: false }),
        Incoming::Stop => {
            engine.handle(Msg::Stop);
            return Some(Remote::Stopped);
        }
        Incoming::Play { semitone, accent, slide } => engine.handle(Msg::Play { semitone, accent, slide }),
        Incoming::Release => engine.handle(Msg::Release),
        Incoming::Drum { voice, accent } => engine.handle(Msg::Hit { voice, accent }),
    }
    None
}

/// Reports whole beats per minute and ignores small wobbles around them.
fn tempo_change(shown: &mut Option<f64>, bpm: Option<f64>) -> Option<Remote> {
    match (bpm, *shown) {
        (Some(bpm), Some(old)) if (bpm - old).abs() < 0.7 => None,
        (Some(bpm), _) => {
            *shown = Some(bpm.round());
            Some(Remote::Tempo(bpm.round() as i32))
        }
        (None, Some(_)) => {
            *shown = None;
            Some(Remote::ClockLost)
        }
        (None, None) => None,
    }
}

impl Sound for Audio {
    fn send(&mut self, msg: Msg) -> bool {
        self.messages.push(msg).is_ok()
    }

    fn position(&self) -> Option<Position> {
        self.heard.borrow_mut().at(Instant::now())
    }

    fn step_age(&self) -> [Duration; 2] {
        self.heard.borrow().step_age(Instant::now())
    }

    fn remote(&mut self) -> Option<Remote> {
        let lost = self.lost.swap(false, Relaxed);
        if lost { Some(Remote::SoundLost) } else { self.remotes.pop().ok() }
    }

    fn read(&mut self, into: &mut Vec<f32>) {
        while let Ok(y) = self.samples.pop() {
            into.push(y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rack::controls::Machine;
    use rack::{App, Command};
    use std::rc::Rc;

    const RATE: f64 = 48000.0;
    const BLOCK: usize = 512;

    #[test]
    fn a_new_default_device_does_not_end_the_sound() {
        assert!(!ends_the_sound(ErrorKind::DeviceChanged));
        assert!(!ends_the_sound(ErrorKind::Xrun));
        assert!(ends_the_sound(ErrorKind::DeviceNotAvailable));
        assert!(ends_the_sound(ErrorKind::StreamInvalidated));
    }

    #[test]
    fn a_sound_device_is_found_like_a_midi_port() {
        let names = ["macbook pro speakers", "scarlett 2i2 usb", "scarlett solo usb", "3"].map(String::from);
        assert_eq!(pick(&names, "speakers"), Ok(0));
        assert_eq!(pick(&names, "2i2"), Ok(1));
        assert_eq!(pick(&names, "2"), Ok(1));
        // A whole name wins over a number
        assert_eq!(pick(&names, "3"), Ok(3));
        assert!(pick(&names, "scarlett").unwrap_err().starts_with("more than one sound device"));
        assert!(pick(&names, "airpods").unwrap_err().starts_with("no sound device"));
        assert!(pick(&[], "1").is_err());
    }

    /// Plays while messages arrive after the given number of samples.
    fn play<T: Sample + FromSample<f32>>(messages: &[(usize, Incoming)], samples: usize) -> Vec<T> {
        let (_messages, inbox) = RingBuffer::new(1);
        let (tell, _remotes) = RingBuffer::new(64);
        let (scope, _samples) = RingBuffer::new(1);
        let (log, _heard) = RingBuffer::new(1);
        let (mut arrive, input) = RingBuffer::new(256);
        let mut player = Player {
            engine: Engine::new(RATE, Song::default()),
            rate: RATE,
            channels: 1,
            inbox,
            midi: Links { input: Some(input), output: None },
            tell,
            scope,
            log,
            logged: None,
            timeline: Timeline::default(),
            outside_bpm: None,
        };
        let begin = Instant::now();
        let after = |n: usize| begin + Duration::from_secs_f64(n as f64 / RATE);
        let mut messages = messages.iter().peekable();
        let mut heard = vec![T::EQUILIBRIUM; samples];
        for (i, out) in heard.chunks_mut(BLOCK).enumerate() {
            let now = i * BLOCK;
            while let Some((at, message)) = messages.next_if(|(at, _)| *at < now) {
                arrive.push((after(*at), *message)).unwrap();
            }
            player.fill(out, after(now), Duration::from_millis(5));
        }
        heard
    }

    fn first_sound(sound: &[f32]) -> Option<usize> {
        sound.iter().position(|y| y.abs() > 1e-6)
    }

    /// A sound card on a clock of its own. A block is played when its time has come and heard
    /// `latency` later.
    struct Card {
        player: Player,
        heard: Heard,
        messages: Producer<Msg>,
        begin: Instant,
        played: usize,
        latency: Duration,
        now: Duration,
    }

    impl Card {
        fn run_until(&mut self, now: Duration) {
            let after = |samples: usize| Duration::from_secs_f64(samples as f64 / RATE);
            while after(self.played) <= now {
                self.player.fill(&mut [0f32; BLOCK], self.begin + after(self.played), self.latency);
                self.played += BLOCK;
            }
            self.now = now;
        }
    }

    struct Wire(Rc<RefCell<Card>>);

    impl Sound for Wire {
        fn send(&mut self, msg: Msg) -> bool {
            self.0.borrow_mut().messages.push(msg).is_ok()
        }

        fn position(&self) -> Option<Position> {
            let mut card = self.0.borrow_mut();
            let now = card.begin + card.now;
            card.heard.at(now)
        }

        fn step_age(&self) -> [Duration; 2] {
            let card = self.0.borrow();
            card.heard.step_age(card.begin + card.now)
        }

        fn read(&mut self, _: &mut Vec<f32>) {}
    }

    /// The interface with a sound card behind it, at 128 beats per minute without shuffle.
    fn wired(latency: Duration) -> (App, Rc<RefCell<Card>>) {
        let mut app = App::new(Song::default(), 1);
        app.restore("[knobs]\ntempo = 128\nshuffle = 0\n").unwrap();
        app.song.drums = Default::default();
        let (messages, inbox) = RingBuffer::new(64);
        let (tell, _remotes) = RingBuffer::new(64);
        let (scope, _samples) = RingBuffer::new(1);
        let (log, heard) = RingBuffer::new(LOG);
        let player = Player {
            engine: Engine::new(RATE, app.song),
            rate: RATE,
            channels: 1,
            inbox,
            midi: Links::default(),
            tell,
            scope,
            log,
            logged: None,
            timeline: Timeline::default(),
            outside_bpm: None,
        };
        let heard = Heard::new(heard);
        let (begin, now) = (Instant::now(), Duration::ZERO);
        let card = Card { player, heard, messages, begin, played: 0, latency, now };
        let card = Rc::new(RefCell::new(card));
        app.connect(Box::new(Wire(card.clone())));
        (app, card)
    }

    /// Samples of a sixteenth at 128 beats per minute
    const STEP: usize = 5625;

    #[test]
    fn what_is_played_by_hand_lands_on_the_step_that_is_heard() {
        let ms = Duration::from_millis;
        for latency in [0, 5, 150, 400].map(ms) {
            let (mut app, card) = wired(latency);
            let go = |app: &mut App, to: Duration| {
                card.borrow_mut().run_until(to);
                app.sync(to);
            };
            go(&mut app, ms(100));
            app.run(Command::RunStop);
            // The engine starts with the next block
            let start = card.borrow().played;
            let heard = |step: usize| Duration::from_secs_f64((start + step * STEP) as f64 / RATE) + latency;

            // Nothing is heard before the latency has passed
            go(&mut app, heard(0) - ms(1));
            assert_eq!(app.playback.step, [None; 2], "{latency:?}");
            go(&mut app, heard(0) + ms(1));
            assert_eq!(app.playback.step, [Some(0); 2], "{latency:?}");

            // Past the middle of a step it is the next one, also around the end of the pattern
            for (step, after, lands) in [(3, 1, 3), (5, 50, 5), (6, 70, 7), (15, 20, 15), (31, 70, 0)] {
                go(&mut app, heard(step) + ms(after));
                assert_eq!(app.playback.step, [Some(step % 16); 2], "{latency:?}");
                app.song.drums = Default::default();
                app.run(Command::Tap(1));
                assert_eq!(app.song.drums[0][1], 1 << lands, "step {step} after {after} ms, {latency:?}");
            }

            app.run(Command::Front(Machine::Bass));
            app.run(Command::StartWriting);
            for (step, after, lands) in [(36, 1, 4), (40, 100, 9)] {
                go(&mut app, heard(step) + ms(after));
                app.run(Command::PlayNote(3));
                assert!(app.song.bass[0][lands].is_note(), "step {step} after {after} ms, {latency:?}");
                assert_eq!(app.song.bass[0][lands].semitone(), 3);
            }
        }
    }

    #[test]
    fn the_log_gives_out_each_position_when_its_time_has_come() {
        let (mut log, heard) = RingBuffer::new(8);
        let mut heard = Heard::new(heard);
        let begin = Instant::now();
        let ms = |n: u64| begin + Duration::from_millis(n);
        let at = |bass: usize, drums: usize| {
            Some(Position {
                step: [bass, drums],
                half_beat: 0,
                pattern: [0; 2],
                queued: [None; 2],
                chain_pos: [0; 2],
            })
        };
        for entry in [(ms(10), at(0, 0)), (ms(20), at(1, 0)), (ms(30), at(1, 1)), (ms(40), None)] {
            log.push(entry).unwrap();
        }
        assert_eq!(heard.at(ms(9)), None);
        assert_eq!(heard.at(ms(10)), at(0, 0));
        // Several at once, as after a slow frame
        assert_eq!(heard.at(ms(35)), at(1, 1));
        assert_eq!(heard.step_age(ms(35)), [Duration::from_millis(15), Duration::from_millis(5)]);
        assert_eq!(heard.at(ms(39)), at(1, 1));
        assert_eq!(heard.at(ms(50)), None);
        assert_eq!(heard.at(ms(60)), None);
    }

    #[test]
    fn a_full_log_catches_up_once_somebody_looks() {
        let (mut app, card) = wired(Duration::ZERO);
        app.sync(Duration::ZERO);
        app.run(Command::RunStop);
        // Half a minute without a frame, as with the terminal in the background
        card.borrow_mut().run_until(Duration::from_secs(30));
        assert!(card.borrow().player.log.is_full());
        app.sync(Duration::from_secs(30));
        let far = card.borrow().player.engine.step;
        card.borrow_mut().run_until(Duration::from_millis(30_200));
        app.sync(Duration::from_millis(30_200));
        assert_eq!(app.playback.step, card.borrow().player.engine.step);
        assert_ne!(app.playback.step, far);
    }

    #[test]
    fn midi_notes_keep_their_distance() {
        let notes = [
            Incoming::Drum { voice: 1, accent: false },
            Incoming::Play { semitone: 0, accent: false, slide: false },
        ];
        for note in notes {
            let delay = |at: usize| first_sound(&play(&[(at, note)], 4096)).unwrap() - at;
            let delays: Vec<_> = [0, 1, 100, 511, 512, 700, 1023, 1500].map(delay).to_vec();
            let (min, max) = (delays.iter().min().unwrap(), delays.iter().max().unwrap());
            // The oscillator runs freely, so the threshold is met a little sooner or later
            assert!(max - min <= 4, "{note:?}: {delays:?}");
            assert!((BLOCK..BLOCK + 20).contains(min), "{note:?}: {delays:?}");
        }
    }

    #[test]
    fn every_sample_format_gets_the_same_sound() {
        let hit = [(0, Incoming::Drum { voice: 1, accent: true })];
        let float: Vec<f32> = play(&hit, 4096);
        let (short, unsigned): (Vec<i16>, Vec<u16>) = (play(&hit, 4096), play(&hit, 4096));
        let (long, byte): (Vec<i32>, Vec<u8>) = (play(&hit, 4096), play(&hit, 4096));
        assert!(float.iter().any(|y| y.abs() > 0.1));
        assert_eq!((short[0], unsigned[0], long[0], byte[0]), (0, 1 << 15, 0, 1 << 7));
        for (i, y) in float.iter().enumerate() {
            let y = *y as f64;
            let off = [
                short[i] as f64 / 32768.0 - y,
                (unsigned[i] as f64 - 32768.0) / 32768.0 - y,
                long[i] as f64 / 2147483648.0 - y,
            ];
            assert!(off.iter().all(|d| d.abs() <= 1.0 / 32768.0), "sample {i}: {off:?}");
            assert!(((byte[i] as f64 - 128.0) / 128.0 - y).abs() <= 1.0 / 128.0, "sample {i}");
        }
    }

    #[test]
    fn midi_messages_stay_in_order() {
        let key = Incoming::Play { semitone: 0, accent: false, slide: false };
        let sound = play(&[(100, key), (100, Incoming::Release), (100, key), (900, Incoming::Stop)], 9600);
        assert!(first_sound(&sound[600..1300]).is_some());
        // The release takes a few milliseconds
        assert_eq!(first_sound(&sound[4000..]), None);
    }
}
