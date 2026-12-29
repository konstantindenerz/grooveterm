mod app;
mod audio;
mod controls;
mod engine;
mod song;
mod ui;
mod wav;

use app::App;
use engine::{Engine, Msg};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind};
use ratatui::crossterm::execute;
use song::Song;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

const USAGE: &str = "\
Acid bassline and drum machine for the terminal

usage: 303-clone [options]

  --half-blocks     for terminals without the Unicode 13 block glyphs
  --render FILE     write the patterns to a WAV file instead of playing
  --bars N          length of the WAV file, 4 if not given
  --help";

#[derive(Default)]
struct Args {
    half_blocks: bool,
    render: Option<PathBuf>,
    bars: Option<u32>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args::default();
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--half-blocks" => args.half_blocks = true,
            "--render" => args.render = Some(value()?.into()),
            "--bars" => args.bars = Some(value()?.parse().map_err(|_| "--bars needs a number")?),
            "--help" | "-h" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            _ => return Err(format!("unknown option {word}")),
        }
    }
    Ok(args)
}

fn main() -> io::Result<()> {
    let args = parse_args().unwrap_or_else(|e| {
        eprintln!("{e}\n\n{USAGE}");
        std::process::exit(2);
    });
    let song = Song::default();
    if let Some(path) = args.render {
        return wav::write(&path, RENDER_RATE, &render(song, args.bars.unwrap_or(4)));
    }

    let mut app = App::new(song);
    app.half_blocks = args.half_blocks;
    app.connect();

    let mut terminal = ratatui::init();
    execute!(io::stdout(), EnableMouseCapture)?;
    let result = run(&mut terminal, &mut app);
    let _ = execute!(io::stdout(), DisableMouseCapture);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    while !app.quit {
        app.sync();
        let mut hits = vec![];
        terminal.draw(|frame| hits = ui::draw(frame, app))?;
        app.hits = hits;

        let mut wait = Duration::from_millis(if app.playing { 25 } else { 100 });
        while event::poll(wait)? {
            match event::read()? {
                Event::Key(e) if e.kind != KeyEventKind::Release => app.key(e),
                Event::Mouse(e) => app.mouse(e),
                _ => {}
            }
            wait = Duration::ZERO;
        }
    }
    Ok(())
}

const RENDER_RATE: u32 = 48000;

fn render(song: Song, bars: u32) -> Vec<f32> {
    let seconds = bars as f64 * 240.0 / song.knobs[controls::TEMPO] as f64;
    let mut engine = Engine::new(RENDER_RATE as f64, song);
    engine.handle(Msg::Run([0, 0]));
    (0..(seconds * RENDER_RATE as f64) as usize).map(|_| engine.tick()).collect()
}
