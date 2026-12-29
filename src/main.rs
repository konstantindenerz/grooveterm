mod audio;
mod files;
mod input;
mod midi;
mod td3;

use audio::Audio;
use rack::{App, Song};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{fs, io};
use td3::{Device, Memory, Slot};

const USAGE: &str = "\
Acid bassline and drum machine for the terminal

usage: grooveterm [options]

  --session FILE    session to open and to save on quit,
                    ~/.config/grooveterm/session.toml if not given
  --half-blocks     for terminals without the Unicode 13 block glyphs
  --render FILE     write the session to a WAV file instead of playing
  --bars N          length of the WAV file, 4 if not given

  --midi-list       show the MIDI ports
  --midi-in PORT    play from this port, number or part of the name
  --midi-out PORT   send notes to this port
  --midi-clock in|out|off
                    follow the clock of the input or send one to the output,
                    out if there is an output
  --midi-channels B,D
                    channels of bassline and drums, 1,10 if not given

  --td3-read SLOT N   copy pattern SLOT (1A1 to 4B8) of a TD-3 to bassline pattern N
  --td3-write N SLOT  replace pattern SLOT of a TD-3 by bassline pattern N. The old one
                      is saved next to the session. Both need --midi-in and --midi-out
  --syx-read FILE N   the same with a .syx file
  --syx-write N FILE

  --help

Own themes go to ~/.config/grooveterm/themes/*.toml";

#[derive(Default)]
struct Args {
    half_blocks: bool,
    session: Option<PathBuf>,
    render: Option<PathBuf>,
    bars: Option<u32>,
    midi: midi::Settings,
    midi_list: bool,
    exchange: Option<Exchange>,
}

/// Copies one bassline pattern, numbered from 0, instead of playing.
enum Exchange {
    ReadDevice(Slot, usize),
    WriteDevice(usize, Slot),
    ReadFile(PathBuf, usize),
    WriteFile(usize, PathBuf),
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
            "--midi-list" => args.midi_list = true,
            "--midi-in" => args.midi.input = Some(value()?),
            "--midi-out" => args.midi.output = Some(value()?),
            "--midi-clock" => {
                args.midi.clock = Some(match value()?.as_str() {
                    "in" => midi::Clock::In,
                    "out" => midi::Clock::Out,
                    "off" => midi::Clock::Off,
                    _ => return Err("--midi-clock is in, out or off".into()),
                })
            }
            "--midi-channels" => {
                let text = value()?;
                let channels: Vec<u8> = text.split(',').flat_map(|c| c.trim().parse()).collect();
                args.midi.channels = match channels[..] {
                    [b @ 1..=16, d @ 1..=16] if b != d => [b, d],
                    _ => return Err("--midi-channels needs two different numbers from 1 to 16".into()),
                };
            }
            "--td3-read" => {
                args.exchange = Some(Exchange::ReadDevice(value()?.parse()?, pattern_number(&value()?)?))
            }
            "--td3-write" => {
                args.exchange = Some(Exchange::WriteDevice(pattern_number(&value()?)?, value()?.parse()?))
            }
            "--syx-read" => {
                args.exchange = Some(Exchange::ReadFile(value()?.into(), pattern_number(&value()?)?))
            }
            "--syx-write" => {
                args.exchange = Some(Exchange::WriteFile(pattern_number(&value()?)?, value()?.into()))
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            _ => return Err(format!("unknown option {word}")),
        }
    }
    Ok(args)
}

fn pattern_number(text: &str) -> Result<usize, String> {
    let number = text.parse().ok().filter(|n| (1..=rack::PATTERNS).contains(n));
    number.map(|n| n - 1).ok_or(format!("{text:?} is no pattern, they go from 1 to {}", rack::PATTERNS))
}

fn put(app: &mut App, n: usize, memory: &Memory) -> Result<(), String> {
    (app.song.bass[n], app.song.timing[0][n]) = memory.pattern()?;
    // They belong to the pattern that was here before
    app.song.locks[n] = Default::default();
    Ok(())
}

/// Returns what to tell the user. The session changes only if a pattern was read.
fn exchange(
    app: &mut App,
    job: &Exchange,
    ports: &midi::Settings,
    backups: &Path,
) -> Result<String, Box<dyn Error>> {
    match job {
        Exchange::ReadDevice(slot, n) => {
            put(app, *n, &Device::new(midi::Dialog::open(ports)?).read(*slot)?)?;
            Ok(format!("Pattern {} now holds {slot}.", n + 1))
        }
        Exchange::WriteDevice(n, slot) => {
            let mut device = Device::new(midi::Dialog::open(ports)?);
            let mut memory = device.read(*slot)?;
            let time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
            let backup = backups.join(format!("td3-{slot}-{time}.syx"));
            fs::create_dir_all(backups)?;
            fs::write(&backup, memory.message(*slot))?;
            memory.set_pattern(&app.song.bass[*n], app.song.timing[0][*n]);
            device.write(*slot, &memory)?;
            Ok(format!("{slot} now holds pattern {}. The old one is in {}.", n + 1, backup.display()))
        }
        Exchange::ReadFile(path, n) => {
            put(app, *n, &Memory::parse(&files::read(path)?)?)?;
            Ok(format!("Pattern {} now holds {}.", n + 1, path.display()))
        }
        Exchange::WriteFile(n, path) => {
            let mut memory = Memory::default();
            memory.set_pattern(&app.song.bass[*n], app.song.timing[0][*n]);
            fs::write(path, memory.message(Slot::default()))?;
            Ok(format!("{} now holds pattern {}.", path.display(), n + 1))
        }
    }
}

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn start() -> io::Result<()> {
    let args = parse_args().unwrap_or_else(|e| {
        eprintln!("{e}\n\n{USAGE}");
        std::process::exit(2);
    });
    if args.midi_list {
        return midi::list().map_err(|e| io::Error::other(e.to_string()));
    }
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |t| t.subsec_nanos());
    let mut app = App::new(Song::default(), seed);
    let fail = |e: Box<dyn Error>| io::Error::other(e.to_string());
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
        return rack::write_wav(&path, RENDER_RATE, &samples).map_err(|e| files::at(&path, e));
    }

    if let Some(job) = args.exchange {
        let folder = session.as_deref().and_then(Path::parent).unwrap_or(Path::new("."));
        println!("{}", exchange(&mut app, &job, &args.midi, folder).map_err(fail)?);
        if let (Exchange::ReadDevice(..) | Exchange::ReadFile(..), Some(path)) = (&job, &session) {
            if let Some(copy) = files::back_up(path)? {
                println!("The session as it was before is in {}.", copy.display());
            }
            files::save_session(&app, path)?;
        }
        return Ok(());
    }

    let (_midi, links) = midi::open(&args.midi).map_err(fail)?;
    match Audio::start(app.song, links) {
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
    // The sound has to end before MIDI does, or the last notes would hang
    drop(app);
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
