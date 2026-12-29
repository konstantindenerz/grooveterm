//! Connects the engine to the sound card. Messages go in and samples come out through ring buffers.

use crate::midi::{Incoming, Links};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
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

pub struct Audio {
    messages: Producer<Msg>,
    samples: Consumer<f32>,
    remotes: Consumer<Remote>,
    shared: Arc<Shared>,
    _stream: cpal::Stream,
}

impl Audio {
    pub fn start(song: Song, mut midi: Links) -> Result<Self, Box<dyn Error>> {
        let device = cpal::default_host().default_output_device().ok_or("no output device")?;
        let config = device.default_output_config()?.config();
        let channels = config.channels as usize;

        let (messages, mut inbox) = RingBuffer::new(64);
        let (mut tell, remotes) = RingBuffer::new(64);
        let (mut scope, samples) = RingBuffer::new(8192);
        let shared = Arc::new(Shared { step: [NONE.into(), NONE.into()], ..Shared::default() });
        let (report, failure) = (shared.clone(), shared.clone());
        let mut engine = Engine::new(config.sample_rate as f64, song);

        let rate = config.sample_rate as f64;
        let mut timeline = Timeline::default();
        let mut outside_bpm = None;

        let fill = move |out: &mut [f32], info: &cpal::OutputCallbackInfo| {
            let at = info.timestamp();
            let latency = at.playback.duration_since(at.callback);
            // When the first sample of this block will be heard
            let heard = timeline.next(Instant::now(), (out.len() / channels) as f64 / rate) + latency;
            while let Ok(msg) = inbox.pop() {
                engine.handle(msg);
            }
            while let Some((at, message)) = midi.input.as_mut().and_then(|queue| queue.pop().ok()) {
                let ago = heard.saturating_duration_since(at).as_secs_f64() * rate;
                if let Some(remote) = receive(&mut engine, message, ago) {
                    let _ = tell.push(remote);
                }
            }
            let bpm = engine.outside_bpm();
            if let Some(remote) = tempo_change(&mut outside_bpm, bpm) {
                let _ = tell.push(remote);
            }
            for (i, frame) in out.chunks_mut(channels).enumerate() {
                let y = engine.tick();
                frame.fill(y);
                // A full buffer only means the display is behind
                let _ = scope.push(y);
                if let Some(queue) = &mut midi.output {
                    for event in engine.events() {
                        let _ = queue.push((heard + Duration::from_secs_f64(i as f64 / rate), event));
                    }
                }
            }
            for m in 0..2 {
                report.step[m].store(engine.step[m].unwrap_or(NONE), Relaxed);
                report.pattern[m].store(engine.pattern[m], Relaxed);
                report.queued[m].store(engine.queued[m].unwrap_or(NONE), Relaxed);
                report.chain_pos[m].store(engine.chain_pos[m], Relaxed);
            }
            report.half_beat.store((engine.beat * 2.0) as usize, Relaxed);
        };
        let failed = move |e: cpal::Error| {
            // A dropout passes, anything else ends the sound
            if e.kind() != cpal::ErrorKind::Xrun {
                failure.lost.store(true, Relaxed);
            }
        };
        let stream = device.build_output_stream(config, fill, failed, None)?;
        stream.play()?;
        Ok(Audio { messages, samples, remotes, shared, _stream: stream })
    }
}

/// The callback runs a little early or late, the sound card does not. Evens out the start of each block.
#[derive(Default)]
struct Timeline(Option<Instant>);

impl Timeline {
    fn next(&mut self, now: Instant, block: f64) -> Instant {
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
        self.0 = Some(start + Duration::from_secs_f64(block));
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
