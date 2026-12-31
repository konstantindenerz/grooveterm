//! MIDI ports. The audio callback only touches ring buffers, everything else runs on the thread of
//! the MIDI system (in) or on one of our own (out).

use midir::{Ignore, MidiIO, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use rack::Event;
use rtrb::{Consumer, Producer, RingBuffer};
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const CLIENT: &str = "grooveterm";

/// Note of the lowest C without octave. The TD-3 uses the same one.
const LOW_C: i32 = 36;
/// Notes of the RD-6 for each voice, see its quick start guide. The accent has none.
const DRUM_NOTES: [u8; 9] = [0, 36, 40, 45, 50, 51, 39, 46, 42];
const PLAIN: u8 = 64;
const ACCENTED: u8 = 127;
/// Notes above this velocity are accented, a common setting of the TD-3
const ACCENT_THRESHOLD: u8 = 95;

const NOTE_OFF: u8 = 0x80;
const NOTE_ON: u8 = 0x90;
const CONTROL: u8 = 0xb0;
const ALL_SOUND_OFF: u8 = 120;
const ALL_NOTES_OFF: u8 = 123;
const CLOCK: u8 = 0xf8;
const START: u8 = 0xfa;
const CONTINUE: u8 = 0xfb;
const STOP: u8 = 0xfc;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Clock {
    /// Follow the clock of the input
    In,
    /// Send ours to the output
    Out,
    Off,
}

pub struct Settings {
    pub input: Option<String>,
    pub output: Option<String>,
    /// Out if there is an output, or else in
    pub clock: Option<Clock>,
    /// Bassline and drums, from 1
    pub channels: [u8; 2],
}

impl Default for Settings {
    fn default() -> Self {
        Settings { input: None, output: None, clock: None, channels: [1, 10] }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Incoming {
    Pulse,
    Start,
    Continue,
    Stop,
    Play { semitone: i32, accent: bool, slide: bool },
    Release,
    Drum { voice: usize, accent: bool },
}

/// The ends of the ring buffers that belong to the audio callback.
#[derive(Default)]
pub struct Links {
    pub input: Option<Consumer<(Instant, Incoming)>>,
    pub output: Option<Producer<(Instant, Event)>>,
}

/// Keeps the ports open.
pub struct Midi {
    _input: Option<MidiInputConnection<()>>,
    _output: Option<Sender>,
}

pub fn list() -> Result<(), Box<dyn Error>> {
    fn show<T: MidiIO>(title: &str, io: &T) {
        println!("{title}");
        for (i, port) in io.ports().iter().enumerate() {
            println!("  {}  {}", i + 1, io.port_name(port).unwrap_or_else(|e| e.to_string()));
        }
    }
    show("Inputs, for --midi-in", &MidiInput::new(CLIENT)?);
    show("Outputs, for --midi-out", &MidiOutput::new(CLIENT)?);
    Ok(())
}

/// Finds a port by its number in the list, its name or a part of its name.
fn find<T: MidiIO>(io: &T, wanted: &str) -> Result<T::Port, String> {
    let ports = io.ports();
    let names: Vec<_> = ports.iter().map(|p| io.port_name(p).unwrap_or_default().to_lowercase()).collect();
    pick(&names, &wanted.to_lowercase()).map(|i| ports[i].clone())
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
        (None, _) => Err(format!("no MIDI port {wanted:?}, see --midi-list")),
        _ => Err(format!("more than one MIDI port matches {wanted:?}, see --midi-list")),
    }
}

pub fn open(settings: &Settings) -> Result<(Midi, Links), Box<dyn Error>> {
    let clock = settings.clock.unwrap_or(if settings.output.is_some() { Clock::Out } else { Clock::In });
    let mut links = Links::default();
    let mut midi = Midi { _input: None, _output: None };
    if let Some(name) = &settings.input {
        let (mut queue, input) = RingBuffer::new(256);
        let mut reader = Reader { channels: settings.channels, clock: clock == Clock::In, held: vec![] };
        let mut port = MidiInput::new(CLIENT)?;
        port.ignore(Ignore::SysexAndActiveSense);
        let on_message = move |_: u64, bytes: &[u8], _: &mut ()| {
            if let Some(message) = reader.read(bytes) {
                let _ = queue.push((Instant::now(), message));
            }
        };
        let place = find(&port, name)?;
        midi._input = Some(port.connect(&place, "in", on_message, ()).map_err(|e| e.to_string())?);
        links.input = Some(input);
    }
    if let Some(name) = &settings.output {
        let port = MidiOutput::new(CLIENT)?;
        let place = find(&port, name)?;
        let connection = port.connect(&place, "out").map_err(|e| e.to_string())?;
        let (output, queue) = RingBuffer::new(1024);
        let writer = Writer { channels: settings.channels, clock: clock == Clock::Out, sounding: None };
        midi._output = Some(Sender::start(connection, queue, writer));
        links.output = Some(output);
    }
    Ok((midi, links))
}

/// Question and answer with one device.
pub struct Dialog {
    output: MidiOutputConnection,
    answers: Receiver<Vec<u8>>,
    _input: MidiInputConnection<()>,
}

impl Dialog {
    pub fn open(settings: &Settings) -> Result<Self, Box<dyn Error>> {
        let (Some(input), Some(output)) = (&settings.input, &settings.output) else {
            return Err("this needs both --midi-in and --midi-out".into());
        };
        let (tell, answers) = mpsc::channel();
        let mut port = MidiInput::new(CLIENT)?;
        port.ignore(Ignore::TimeAndActiveSense);
        let place = find(&port, input)?;
        let hear = move |_: u64, bytes: &[u8], _: &mut ()| _ = tell.send(bytes.to_vec());
        let _input = port.connect(&place, "in", hear, ()).map_err(|e| e.to_string())?;
        let port = MidiOutput::new(CLIENT)?;
        let place = find(&port, output)?;
        let output = port.connect(&place, "out").map_err(|e| e.to_string())?;
        Ok(Dialog { output, answers, _input })
    }

    /// Sends a message and waits for the answer that fits. Everything else is ignored.
    pub fn ask(
        &mut self,
        message: &[u8],
        fits: impl Fn(&[u8]) -> bool,
        patience: Duration,
    ) -> Result<Vec<u8>, String> {
        self.output.send(message).map_err(|e| e.to_string())?;
        let end = Instant::now() + patience;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let answer = self.answers.recv_timeout(left).map_err(|_| "no answer from the device")?;
            if fits(&answer) {
                return Ok(answer);
            }
        }
    }
}

/// Turns MIDI messages into what the engine understands.
struct Reader {
    channels: [u8; 2],
    clock: bool,
    /// Keys down on the bassline channel with their accent, the latest last
    held: Vec<(u8, bool)>,
}

impl Reader {
    fn read(&mut self, bytes: &[u8]) -> Option<Incoming> {
        match *bytes {
            [CLOCK] if self.clock => Some(Incoming::Pulse),
            [START] if self.clock => Some(Incoming::Start),
            [CONTINUE] if self.clock => Some(Incoming::Continue),
            [STOP] if self.clock => Some(Incoming::Stop),
            [status, note, velocity] => {
                let channel = (status & 15) + 1;
                let down = status & 0xf0 == NOTE_ON && velocity > 0;
                let up = status & 0xf0 == NOTE_OFF || status & 0xf0 == NOTE_ON && velocity == 0;
                let accent = velocity > ACCENT_THRESHOLD;
                let all_off = status & 0xf0 == CONTROL && [ALL_SOUND_OFF, ALL_NOTES_OFF].contains(&note);
                if channel == self.channels[0] && (down || up) {
                    self.key(note, down, accent)
                } else if channel == self.channels[0] && all_off {
                    self.held.clear();
                    Some(Incoming::Release)
                } else if channel == self.channels[1] && down {
                    let voice = DRUM_NOTES.iter().position(|n| *n == note).filter(|v| *v > 0)?;
                    Some(Incoming::Drum { voice, accent })
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// The latest key sounds. Notes that overlap slide.
    fn key(&mut self, note: u8, down: bool, accent: bool) -> Option<Incoming> {
        let before = self.held.last().copied();
        self.held.retain(|(n, _)| *n != note);
        if down {
            self.held.push((note, accent));
        }
        let play = |(note, accent): (u8, bool), slide| {
            // Further down or up the filter has nothing left to do
            let semitone = (note as i32 - LOW_C).clamp(-24, 48);
            Some(Incoming::Play { semitone, accent, slide })
        };
        match self.held.last().copied() {
            Some(now) if down => play(now, before.is_some()),
            Some(now) if before != Some(now) => play(now, true),
            Some(_) => None,
            None => before.map(|_| Incoming::Release),
        }
    }
}

/// Turns events of the engine into MIDI messages.
struct Writer {
    channels: [u8; 2],
    clock: bool,
    sounding: Option<u8>,
}

impl Writer {
    fn write(&mut self, event: Event, mut send: impl FnMut(&[u8])) {
        let [bass, drums] = self.channels.map(|c| c - 1);
        let velocity = |accent| if accent { ACCENTED } else { PLAIN };
        match event {
            Event::Clock if self.clock => send(&[CLOCK]),
            Event::Start if self.clock => send(&[START]),
            Event::Stop if self.clock => send(&[STOP]),
            Event::Clock | Event::Start | Event::Stop => {}
            Event::Note { semitone, accent, slide } => {
                let note = (LOW_C + semitone).clamp(0, 127) as u8;
                let before = self.sounding.replace(note);
                // Sliding to the same note is the same as holding it
                if slide && before == Some(note) {
                    return;
                }
                if let Some(old) = before.filter(|_| !slide) {
                    send(&[NOTE_OFF | bass, old, 0]);
                }
                send(&[NOTE_ON | bass, note, velocity(accent)]);
                // The overlap makes the other device slide
                if let Some(old) = before.filter(|_| slide) {
                    send(&[NOTE_OFF | bass, old, 0]);
                }
            }
            Event::NoteOff => {
                if let Some(old) = self.sounding.take() {
                    send(&[NOTE_OFF | bass, old, 0]);
                }
            }
            Event::Drum { voice, accent } => {
                let note = DRUM_NOTES[voice];
                send(&[NOTE_ON | drums, note, velocity(accent)]);
                send(&[NOTE_OFF | drums, note, 0]);
            }
        }
    }
}

const SPIN: Duration = Duration::from_micros(200);
const POLL: Duration = Duration::from_millis(1);

/// Sleeping takes up to a quarter longer than asked for on macOS, so this comes closer in steps and
/// spins for the rest.
fn wait_until(at: Instant) {
    loop {
        let left = at.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        if left > SPIN {
            thread::sleep(left.mul_f32(0.7));
        } else {
            std::hint::spin_loop();
        }
    }
}

/// Thread that sends each event at its time.
struct Sender {
    quit: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Sender {
    fn start(
        mut port: MidiOutputConnection,
        mut queue: Consumer<(Instant, Event)>,
        mut writer: Writer,
    ) -> Self {
        let quit = Arc::new(AtomicBool::new(false));
        let done = quit.clone();
        let thread = thread::spawn(move || {
            let mut running = false;
            while !done.load(Relaxed) {
                let Ok((at, event)) = queue.pop() else {
                    thread::sleep(POLL);
                    continue;
                };
                wait_until(at);
                running = event == Event::Start || running && event != Event::Stop;
                // A device that was unplugged must not end the program
                writer.write(event, |bytes| _ = port.send(bytes));
            }
            writer.write(Event::NoteOff, |bytes| _ = port.send(bytes));
            if running {
                writer.write(Event::Stop, |bytes| _ = port.send(bytes));
            }
            let _ = port.send(&[CONTROL | (writer.channels[0] - 1), ALL_NOTES_OFF, 0]);
        });
        Sender { quit, thread: Some(thread) }
    }
}

impl Drop for Sender {
    fn drop(&mut self) {
        self.quit.store(true, Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(writer: &mut Writer, events: &[Event]) -> Vec<Vec<u8>> {
        let mut sent = vec![];
        for event in events {
            writer.write(*event, |bytes| sent.push(bytes.to_vec()));
        }
        sent
    }

    #[test]
    fn a_slide_overlaps_and_an_accent_is_loud() {
        let mut w = Writer { channels: [1, 10], clock: true, sounding: None };
        let note = |semitone, accent, slide| Event::Note { semitone, accent, slide };
        let sent = written(&mut w, &[note(0, false, false), note(12, true, true), Event::NoteOff]);
        assert_eq!(sent, [vec![0x90, 36, 64], vec![0x90, 48, 127], vec![0x80, 36, 0], vec![0x80, 48, 0]]);
        assert_eq!(written(&mut w, &[Event::Drum { voice: 2, accent: false }])[0], [0x99, 40, 64]);
        w.clock = false;
        assert!(written(&mut w, &[Event::Start, Event::Clock, Event::Stop]).is_empty());
    }

    #[test]
    fn overlapping_keys_slide_and_fall_back() {
        let mut r = Reader { channels: [1, 10], clock: true, held: vec![] };
        let play = |semitone, accent, slide| Some(Incoming::Play { semitone, accent, slide });
        assert_eq!(r.read(&[0x90, 36, 64]), play(0, false, false));
        assert_eq!(r.read(&[0x90, 48, 127]), play(12, true, true));
        assert_eq!(r.read(&[0x80, 48, 0]), play(0, false, true));
        assert_eq!(r.read(&[0x90, 36, 0]), Some(Incoming::Release));
        assert_eq!(r.read(&[0x80, 36, 0]), None);
        assert_eq!(r.read(&[0x99, 42, 100]), Some(Incoming::Drum { voice: 8, accent: true }));
        assert_eq!(r.read(&[0x99, 0, 100]), None);
        assert_eq!(r.read(&[0x91, 36, 100]), None);
        assert_eq!(r.read(&[0xfa]), Some(Incoming::Start));
        r.clock = false;
        assert_eq!(r.read(&[0xf8]), None);
    }

    #[test]
    fn all_notes_off_lets_go_of_every_key() {
        for controller in [120, 123] {
            let mut r = Reader { channels: [1, 10], clock: true, held: vec![] };
            let play = |semitone, slide| Some(Incoming::Play { semitone, accent: false, slide });
            assert_eq!(r.read(&[0x90, 36, 64]), play(0, false));
            assert_eq!(r.read(&[0x90, 48, 64]), play(12, true));
            // Not for the bassline, and not one of the two
            assert_eq!(r.read(&[0xb9, controller, 0]), None);
            assert_eq!(r.read(&[0xb1, controller, 0]), None);
            assert_eq!(r.read(&[0xb0, 7, 0]), None);
            assert_eq!(r.held.len(), 2);
            assert_eq!(r.read(&[0xb0, controller, 0]), Some(Incoming::Release));
            assert!(r.held.is_empty());
            // Also if no key is down here: the engine may have missed how the last one went up
            assert_eq!(r.read(&[0xb0, controller, 0]), Some(Incoming::Release));
            // Nothing is left to fall back to, and the next key does not slide
            assert_eq!(r.read(&[0x80, 48, 0]), None);
            assert_eq!(r.read(&[0x90, 43, 64]), play(7, false));
        }
    }

    #[test]
    fn ports_are_found_by_number_or_part_of_the_name() {
        let names = ["td-3", "td-3-mo", "rd-6"].map(String::from);
        assert_eq!(pick(&names, "td-3"), Ok(0));
        assert_eq!(pick(&names, "mo"), Ok(1));
        assert_eq!(pick(&names, "3"), Ok(2));
        assert!(pick(&names, "td").is_err());
        assert!(pick(&names, "808").is_err());
    }
}

/// These need a MIDI system and a sound card, so they only run when asked for:
/// `cargo test --release -- --ignored --nocapture --test-threads 1`. They use virtual ports of
/// their own and play silence.
#[cfg(all(test, unix))]
mod loopback {
    use super::*;
    use crate::audio::Audio;
    use midir::os::unix::{VirtualInput, VirtualOutput};
    use rack::{Msg, Remote, Song, Sound};

    fn silent_song() -> Song {
        let mut app = rack::App::new(Song::default(), 1);
        app.restore("[knobs]\nvolume = 0\ndrum_volume = 0\nshuffle = 0\ntempo = 128").unwrap();
        app.song
    }

    /// Mean and spread of the distances between the times, in milliseconds.
    fn spread(times: &[Instant]) -> (f64, f64, f64) {
        let steps: Vec<_> = times.windows(2).map(|t| (t[1] - t[0]).as_secs_f64() * 1e3).collect();
        let mean = steps.iter().sum::<f64>() / steps.len() as f64;
        let off = |s: &f64| (s - mean).abs();
        let rms = (steps.iter().map(|s| off(s).powi(2)).sum::<f64>() / steps.len() as f64).sqrt();
        (mean, rms, steps.iter().map(off).fold(0.0, f64::max))
    }

    #[test]
    #[ignore = "needs a sound card"]
    fn sends_an_even_clock() {
        let name = format!("clone-test-out-{}", std::process::id());
        let (tell, heard) = mpsc::channel();
        let listener = MidiInput::new("test").unwrap();
        let hear = move |_: u64, bytes: &[u8], _: &mut ()| {
            let _ = tell.send((Instant::now(), bytes.to_vec()));
        };
        let _port = listener.create_virtual(&name, hear, ()).unwrap();

        let settings = Settings { output: Some(name), ..Settings::default() };
        let (midi, links) = open(&settings).unwrap();
        let mut audio = Audio::start(silent_song(), links).unwrap();
        audio.send(Msg::Run([0, 0]));
        thread::sleep(Duration::from_secs(10));
        drop(audio);
        drop(midi);

        let all: Vec<_> = heard.try_iter().collect();
        assert_eq!(all[0].1, [START]);
        assert!(all.iter().any(|(_, bytes)| bytes == &[STOP]));
        let clocks: Vec<_> = all.iter().filter(|(_, b)| b == &[CLOCK]).map(|(t, _)| *t).collect();
        let (mean, rms, worst) = spread(&clocks[24..]);
        println!("{} pulses, mean {mean:.3} ms, spread {rms:.3} ms, worst {worst:.3} ms", clocks.len());
        assert!((mean - 60_000.0 / 24.0 / 128.0).abs() < 0.05);
        assert!(all.iter().any(|(_, b)| b[0] == 0x90) && all.iter().any(|(_, b)| b[0] == 0x99));
    }

    #[test]
    #[ignore = "needs a sound card"]
    fn follows_a_clock() {
        let name = format!("clone-test-in-{}", std::process::id());
        let mut master = MidiOutput::new("test").unwrap().create_virtual(&name).unwrap();
        // Port lists are updated a moment later
        thread::sleep(Duration::from_millis(300));
        let settings = Settings { input: Some(name), ..Settings::default() };
        let (_midi, links) = open(&settings).unwrap();
        let mut audio = Audio::start(silent_song(), links).unwrap();
        thread::sleep(Duration::from_millis(300));

        master.send(&[START]).unwrap();
        let start = Instant::now();
        for i in 0..240 {
            let at = start + Duration::from_secs_f64(i as f64 * 60.0 / 24.0 / 140.0);
            thread::sleep(at.saturating_duration_since(Instant::now()));
            master.send(&[CLOCK]).unwrap();
        }
        assert!(audio.position().is_some());
        master.send(&[STOP]).unwrap();
        thread::sleep(Duration::from_millis(100));
        assert!(audio.position().is_none());
        let told: Vec<_> = std::iter::from_fn(|| audio.remote()).collect();
        println!("{told:?}");
        assert!(told.contains(&Remote::Started) && told.contains(&Remote::Stopped));
        assert!(told.contains(&Remote::Tempo(140)));
    }

    #[test]
    #[ignore = "needs a sound card"]
    fn stays_on_the_pulse_when_the_clock_pauses_before_a_start() {
        let id = std::process::id();
        let (from, to) = (format!("clone-test-master-{id}"), format!("clone-test-heard-{id}"));
        let mut master = MidiOutput::new("test").unwrap().create_virtual(&from).unwrap();
        let (tell, heard) = mpsc::channel();
        let hear = move |_: u64, bytes: &[u8], _: &mut ()| {
            let _ = tell.send((Instant::now(), bytes.to_vec()));
        };
        let _port = MidiInput::new("test").unwrap().create_virtual(&to, hear, ()).unwrap();
        thread::sleep(Duration::from_millis(300));
        let settings =
            Settings { input: Some(from), output: Some(to), clock: Some(Clock::In), ..Settings::default() };
        let (_midi, links) = open(&settings).unwrap();
        let _audio = Audio::start(silent_song(), links).unwrap();
        thread::sleep(Duration::from_millis(300));

        /// Starts and sends pulses at 120 BPM. Returns when each one left.
        fn run(master: &mut MidiOutputConnection, pulses: usize) -> Vec<Instant> {
            master.send(&[START]).unwrap();
            let start = Instant::now();
            let mut pulse = |i| {
                let at = start + Duration::from_secs_f64(i as f64 / 48.0);
                thread::sleep(at.saturating_duration_since(Instant::now()));
                master.send(&[CLOCK]).unwrap();
                Instant::now()
            };
            (0..pulses).map(&mut pulse).collect()
        }
        run(&mut master, 96);
        master.send(&[STOP]).unwrap();
        // Nearly five pulses without a clock
        thread::sleep(Duration::from_millis(100));
        let pulses = run(&mut master, 168);
        thread::sleep(Duration::from_millis(100));

        // The kick is on every beat. The first two beats are for catching up, the last has no pulse
        let is_kick = |bytes: &[u8]| bytes[..2] == [0x99, DRUM_NOTES[1]];
        let kicks: Vec<_> = heard
            .try_iter()
            .filter(|(at, bytes)| is_kick(bytes) && (pulses[60]..pulses[160]).contains(at))
            .collect();
        assert_eq!(kicks.len(), 4);
        for (kick, _) in kicks {
            let apart = |pulse: &Instant| (kick.max(*pulse) - kick.min(*pulse)).as_secs_f64() * 1e3;
            let off = pulses.iter().step_by(24).map(apart).fold(f64::MAX, f64::min);
            assert!(off < 8.0, "a kick is {off:.1} ms away from the pulse of its beat");
        }
    }
}
