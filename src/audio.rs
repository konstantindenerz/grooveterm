//! Connects the engine to the sound card. Messages go in and samples come out through ring buffers.

use crate::midi::{Incoming, Links};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, ErrorKind, FromSample, I24, Sample, SampleFormat, SizedSample, StreamConfig};
use rack::{Engine, Msg, Position, Remote, Song, Sound};
use rtrb::{Consumer, Producer, RingBuffer};
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

const NONE: usize = usize::MAX;

/// Where the sequencer is, for the display.
#[derive(Default)]
struct Shared {
    step: [AtomicUsize; 2],
    half_beat: AtomicUsize,
    pattern: [AtomicUsize; 2],
    queued: [AtomicUsize; 2],
    chain_pos: [AtomicUsize; 2],
    lost: AtomicBool,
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
    shared: Arc<Shared>,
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
        let shared = Arc::new(Shared { step: [NONE.into(), NONE.into()], ..Shared::default() });
        let player = Player {
            engine: Engine::new(rate, song),
            rate,
            channels,
            inbox,
            midi,
            tell,
            scope,
            report: shared.clone(),
            timeline: Timeline::default(),
            outside_bpm: None,
        };
        // A sound card without a sound server may take nothing but whole numbers
        let stream = match format {
            SampleFormat::F32 => stream::<f32>(&device, config, player),
            SampleFormat::F64 => stream::<f64>(&device, config, player),
            SampleFormat::I8 => stream::<i8>(&device, config, player),
            SampleFormat::I16 => stream::<i16>(&device, config, player),
            SampleFormat::I24 => stream::<I24>(&device, config, player),
            SampleFormat::I32 => stream::<i32>(&device, config, player),
            SampleFormat::I64 => stream::<i64>(&device, config, player),
            SampleFormat::U8 => stream::<u8>(&device, config, player),
            SampleFormat::U16 => stream::<u16>(&device, config, player),
            SampleFormat::U32 => stream::<u32>(&device, config, player),
            SampleFormat::U64 => stream::<u64>(&device, config, player),
            other => return Err(format!("the sound device wants samples as {other}").into()),
        }?;
        stream.play()?;
        Ok((Audio { messages, samples, remotes, shared, _stream: stream }, refused))
    }
}

/// Builds the stream for the kind of samples the device takes.
fn stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    mut player: Player,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let failure = player.report.clone();
    let fill = move |out: &mut [T], info: &cpal::OutputCallbackInfo| {
        let at = info.timestamp();
        player.fill(out, Instant::now(), at.playback.duration_since(at.callback));
    };
    let failed = move |e: cpal::Error| {
        if ends_the_sound(e.kind()) {
            failure.lost.store(true, Relaxed);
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
    report: Arc<Shared>,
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
        let (report, engine) = (&self.report, &self.engine);
        for m in 0..2 {
            report.step[m].store(engine.step[m].unwrap_or(NONE), Relaxed);
            report.pattern[m].store(engine.pattern[m], Relaxed);
            report.queued[m].store(engine.queued[m].unwrap_or(NONE), Relaxed);
            report.chain_pos[m].store(engine.chain_pos[m], Relaxed);
        }
        report.half_beat.store((engine.beat * 2.0) as usize, Relaxed);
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
        let s = &self.shared;
        let step = [s.step[0].load(Relaxed), s.step[1].load(Relaxed)];
        (!step.contains(&NONE)).then(|| Position {
            step,
            half_beat: s.half_beat.load(Relaxed),
            pattern: std::array::from_fn(|m| s.pattern[m].load(Relaxed)),
            queued: std::array::from_fn(|m| Some(s.queued[m].load(Relaxed)).filter(|q| *q != NONE)),
            chain_pos: std::array::from_fn(|m| s.chain_pos[m].load(Relaxed)),
        })
    }

    fn remote(&mut self) -> Option<Remote> {
        let lost = self.shared.lost.swap(false, Relaxed);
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
        let (mut arrive, input) = RingBuffer::new(256);
        let mut player = Player {
            engine: Engine::new(RATE, Song::default()),
            rate: RATE,
            channels: 1,
            inbox,
            midi: Links { input: Some(input), output: None },
            tell,
            scope,
            report: Arc::default(),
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
