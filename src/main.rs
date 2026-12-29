mod audio;
mod files;
mod input;

use audio::Audio;
use rack::{App, Song};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const USAGE: &str = "\
Acid bassline and drum machine for the terminal

usage: 303-clone [options]

  --session FILE    session to open and to save on quit,
                    ~/.config/303-clone/session.toml if not given
  --half-blocks     for terminals without the Unicode 13 block glyphs
  --render FILE     write the session to a WAV file instead of playing
  --bars N          length of the WAV file, 4 if not given
  --help

Own themes go to ~/.config/303-clone/themes/*.toml";

#[derive(Default)]
struct Args {
    half_blocks: bool,
    session: Option<PathBuf>,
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
            "--session" => args.session = Some(value()?.into()),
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
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |t| t.subsec_nanos());
    let mut app = App::new(Song::default(), seed);
    let config = files::config_dir();
    if let Some(dir) = &config {
        files::load_themes(&mut app, &dir.join("themes"))?;
    }
    let session = args.session.or_else(|| Some(config?.join("session.toml")));
    if let Some(path) = &session {
        // Starting over would replace the file on quit, so better stop here
        files::load_session(&mut app, path)?;
    }
    if let Some(path) = args.render {
        let samples = app.render(RENDER_RATE, args.bars.unwrap_or(4));
        return rack::write_wav(&path, RENDER_RATE, &samples);
    }

    match Audio::start(app.song) {
        Ok(audio) => app.connect(Box::new(audio)),
        Err(e) => app.message = format!("No sound: {e}"),
    }

    let mut terminal = ratatui::init();
    execute!(io::stdout(), EnableMouseCapture)?;
    let result = run(&mut terminal, &mut app, args.half_blocks);
    let _ = execute!(io::stdout(), DisableMouseCapture);
    ratatui::restore();
    if let Some(path) = &session {
        files::save_session(&app, path)?;
    }
    result
}

const RENDER_RATE: u32 = 48000;

fn run(terminal: &mut DefaultTerminal, app: &mut App, half_blocks: bool) -> io::Result<()> {
    let start = Instant::now();
    while !app.quit {
        app.sync(start.elapsed());
        terminal.draw(|frame| {
            rack::draw(app, frame.buffer_mut());
            if half_blocks {
                panelkit::replace_sextants(frame.buffer_mut());
            }
        })?;

        let mut wait = Duration::from_millis(if app.playback.running { 25 } else { 100 });
        while event::poll(wait)? {
            app.sync(start.elapsed());
            input::handle(app, event::read()?);
            wait = Duration::ZERO;
        }
    }
    Ok(())
}
