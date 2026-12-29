mod controls;
mod engine;
mod song;
mod wav;

use engine::{Engine, Msg};
use song::Song;
use std::path::Path;

const RATE: u32 = 48000;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag, path] if flag == "--render" => render(Path::new(path), Song::default(), 4),
        _ => {
            eprintln!("usage: 303-clone --render FILE");
            std::process::exit(2);
        }
    }
}

fn render(path: &Path, song: Song, bars: u32) -> std::io::Result<()> {
    let seconds = bars as f64 * 240.0 / song.knobs[controls::TEMPO] as f64;
    let mut engine = Engine::new(RATE as f64, song);
    engine.handle(Msg::Run([0, 0]));
    let samples: Vec<f32> = (0..(seconds * RATE as f64) as usize).map(|_| engine.tick()).collect();
    wav::write(path, RATE, &samples)
}
