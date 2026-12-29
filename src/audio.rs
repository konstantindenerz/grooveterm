//! Connects the engine to the sound card. Messages go in and samples come out through ring buffers.

use crate::engine::{Engine, Msg};
use crate::song::Song;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rtrb::{Consumer, Producer, RingBuffer};
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const NONE: usize = usize::MAX;

/// Where the sequencer is, for the display.
#[derive(Default)]
struct Shared {
    step: AtomicUsize,
    pattern: [AtomicUsize; 2],
    queued: [AtomicUsize; 2],
    chain_pos: [AtomicUsize; 2],
}

pub struct Position {
    pub step: usize,
    pub pattern: [usize; 2],
    pub queued: [Option<usize>; 2],
    pub chain_pos: [usize; 2],
}

pub struct Audio {
    messages: Producer<Msg>,
    samples: Consumer<f32>,
    shared: Arc<Shared>,
    _stream: cpal::Stream,
}

impl Audio {
    pub fn start(song: Song) -> Result<Self, Box<dyn Error>> {
        let device = cpal::default_host().default_output_device().ok_or("no output device")?;
        let config = device.default_output_config()?.config();
        let channels = config.channels as usize;

        let (messages, mut inbox) = RingBuffer::new(64);
        let (mut scope, samples) = RingBuffer::new(8192);
        let shared = Arc::new(Shared { step: NONE.into(), ..Shared::default() });
        let report = shared.clone();
        let mut engine = Engine::new(config.sample_rate as f64, song);

        let fill = move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
            while let Ok(msg) = inbox.pop() {
                engine.handle(msg);
            }
            for frame in out.chunks_mut(channels) {
                let y = engine.tick();
                frame.fill(y);
                // A full buffer only means the display is behind
                let _ = scope.push(y);
            }
            for m in 0..2 {
                report.pattern[m].store(engine.pattern[m], Relaxed);
                report.queued[m].store(engine.queued[m].unwrap_or(NONE), Relaxed);
                report.chain_pos[m].store(engine.chain_pos[m], Relaxed);
            }
            report.step.store(engine.step.unwrap_or(NONE), Relaxed);
        };
        let stream = device.build_output_stream(config, fill, |_| {}, None)?;
        stream.play()?;
        Ok(Audio { messages, samples, shared, _stream: stream })
    }

    /// False if the queue is full.
    pub fn send(&mut self, msg: Msg) -> bool {
        self.messages.push(msg).is_ok()
    }

    pub fn position(&self) -> Option<Position> {
        let s = &self.shared;
        let step = s.step.load(Relaxed);
        (step != NONE).then(|| Position {
            step,
            pattern: std::array::from_fn(|m| s.pattern[m].load(Relaxed)),
            queued: std::array::from_fn(|m| Some(s.queued[m].load(Relaxed)).filter(|q| *q != NONE)),
            chain_pos: std::array::from_fn(|m| s.chain_pos[m].load(Relaxed)),
        })
    }

    pub fn read_samples(&mut self, into: &mut Vec<f32>) {
        while let Ok(y) = self.samples.pop() {
            into.push(y);
        }
    }
}
