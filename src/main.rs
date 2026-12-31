mod audio;
mod files;
mod input;
mod keeper;
mod midi;
mod td3;

use audio::Audio;
use keeper::Keeper;
use rack::controls::Machine;
use rack::{App, Song};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{DisableMouseCapture, EnableMouseCapture, Event};
use ratatui::crossterm::execute;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use std::collections::VecDeque;
use std::error::Error;
use std::io::Write;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{fs, io};
use td3::{Device, Memory, Slot};

const USAGE: &str = "\
Acid bassline and drum machine for the terminal

usage: grooveterm [options]

  --session FILE    session to open and to keep saved,
                    ~/.config/grooveterm/session.toml if not given
  --half-blocks     for terminals without the Unicode 13 block glyphs
  --audio-device NAME
                    play through this sound device, number or part of the name
                    from --midi-list, the one of the system if not given
  --buffer FRAMES   length of the blocks the sound device asks for, 16 to 8192.
                    Short ones follow the keys sooner and crackle more easily
  --render FILE     write the session to a WAV file instead of playing
  --bars N          length of the WAV file, 4 if not given
  --bits 16|24      sample size of the WAV file, 16 if not given
  --stems           also write the bassline and the drums alone, for out.wav to
                    out-bass.wav and out-drums.wav. Each one passes the limiter
                    alone, so the two do not add up exactly to the mix

  --midi-list       show the MIDI ports and the sound devices
  --midi-in PORT    play from this port, number or part of the name
  --midi-out PORT   send notes to this port
  --midi-clock in|out|off
                    follow the clock of the input or send one to the output,
                    out if there is an output
  --midi-channels B,D
                    channels of bassline and drums, 1,10 if not given. The drums
                    use the notes of the RD-6, in and out: 36 bass drum, 40 snare,
                    45 low tom, 50 high tom, 51 cymbal, 39 clap, 46 open hat,
                    42 closed hat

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
    bits: Option<u16>,
    stems: bool,
    audio: audio::Settings,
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
            "--bars" => {
                let bars = value()?.parse().ok().filter(|n| (1..=MAX_BARS).contains(n));
                args.bars = Some(bars.ok_or(format!("--bars needs a number from 1 to {MAX_BARS}"))?);
            }
            "--bits" => {
                args.bits = Some(match value()?.as_str() {
                    "16" => 16,
                    "24" => 24,
                    _ => return Err("--bits is 16 or 24".into()),
                })
            }
            "--stems" => args.stems = true,
            "--audio-device" => args.audio.device = Some(value()?),
            "--buffer" => {
                let frames = value()?.parse().ok().filter(|n| (16..=8192).contains(n));
                args.audio.buffer = Some(frames.ok_or("--buffer needs a number from 16 to 8192")?);
            }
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

/// A write that failed leaves the device in doubt, so the message has to name the copy.
fn after_backup(error: &str, backup: &Path) -> String {
    format!("{error}. The old pattern is in {}.", backup.display())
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
            device.write(*slot, &memory).map_err(|e| after_backup(&e, &backup))?;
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

/// Writes the mix, and with `stems` each machine alone next to it. Returns what to tell the user.
fn render(app: &App, path: &Path, bars: u32, bits: u16, stems: bool) -> io::Result<String> {
    let mut files = vec![(path.to_path_buf(), None)];
    if stems {
        files.push((stem(path, "bass"), Some(Machine::Bass)));
        files.push((stem(path, "drums"), Some(Machine::Drums)));
    }
    let mut seconds = 0.0;
    for (file, only) in &files {
        let samples = app.render(RENDER_RATE, bars, *only);
        seconds = samples.len() as f64 / RENDER_RATE as f64;
        rack::write_wav(file, RENDER_RATE, bits, &samples).map_err(|e| files::at(file, e))?;
    }
    let names: Vec<_> = files.iter().map(|(file, _)| file.display().to_string()).collect();
    let names = match &names[..] {
        [mix, bass, drums] => format!("{mix}, {bass} and {drums}"),
        _ => names.concat(),
    };
    let unit = if bars == 1 { "bar" } else { "bars" };
    Ok(format!("Wrote {bars} {unit}, {seconds:.1} s, to {names}."))
}

/// `out.wav` becomes `out-bass.wav`.
fn stem(path: &Path, machine: &str) -> PathBuf {
    let mut name = path.file_stem().unwrap_or_default().to_os_string();
    name.push(format!("-{machine}"));
    if let Some(extension) = path.extension() {
        name.push(".");
        name.push(extension);
    }
    path.with_file_name(name)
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
        let listed = midi::list().and_then(|()| audio::list());
        return listed.map_err(|e| io::Error::other(e.to_string()));
    }
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |t| t.subsec_nanos());
    let mut app = App::new(Song::default(), seed);
    let fail = |e: Box<dyn Error>| io::Error::other(e.to_string());
    let config = files::config_dir();
    let mut notices = VecDeque::new();
    let themes = config.as_ref().map(|dir| files::load_themes(&mut app, &dir.join("themes")));
    for (short, long) in themes.unwrap_or_default() {
        // Seen after quitting, the screen has room for one line
        eprintln!("{long}");
        notices.push_back(short);
    }
    let only_reads = args.render.is_some()
        || matches!(args.exchange, Some(Exchange::WriteDevice(..) | Exchange::WriteFile(..)));
    if let Some(path) = args.session.as_deref().filter(|_| only_reads) {
        // Without the file it would be the start song that ends up there
        files::read(path)?;
    }
    let session = args.session.or_else(|| Some(config?.join("session.toml")));
    // Starting over would replace a broken file with the first change, so better stop here
    let loaded = session.as_deref().map(|path| files::load_session(&mut app, path)).transpose()?;
    let (known, ignored) = loaded.unwrap_or_default();
    if let Some(notice) = ignored {
        eprintln!("{notice}");
        notices.push_back(notice);
    }
    if let Some(path) = args.render {
        let text = render(&app, &path, args.bars.unwrap_or(4), args.bits.unwrap_or(16), args.stems)?;
        println!("{text}");
        return Ok(());
    }

    if let Some(job) = args.exchange {
        let folder = session.as_deref().and_then(Path::parent).unwrap_or(Path::new("."));
        println!("{}", exchange(&mut app, &job, &args.midi, folder).map_err(fail)?);
        if let (Exchange::ReadDevice(..) | Exchange::ReadFile(..), Some(path)) = (&job, &session) {
            if let Some(copy) = files::back_up(path)? {
                println!("The session as it was before is in {}.", copy.display());
            }
            files::save_session(path, &app.session(), known.as_deref()).map_err(|e| files::at(path, e))?;
        }
        return Ok(());
    }

    let (_midi, links) = midi::open(&args.midi).map_err(fail)?;
    match Audio::open(app.song, links, &args.audio) {
        Ok((audio, refused)) => {
            app.connect(Box::new(audio));
            if let (Some(why), Some(frames)) = (refused, args.audio.buffer) {
                let short = format!("The sound device refused a buffer of {frames} frames and uses its own.");
                eprintln!("{short} {why}");
                notices.push_back(short);
            }
        }
        // Someone who names a device wants to know before the screen is up
        Err(e) if args.audio.device.is_some() => return Err(fail(e)),
        Err(e) => notices.push_front(format!("No sound: {e}")),
    }
    if !has_true_colour(|name| std::env::var(name).ok()) {
        notices.push_back("No sign of true colour. If this looks wrong, try another terminal.".into());
    }

    let place = session.clone();
    let mut keeper = Keeper::new(&app, session, known);
    if keeper.warning().is_some() || !notices.is_empty() {
        app.message.clear();
    }
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [SIGTERM, SIGINT, SIGHUP] {
        signal_hook::flag::register(signal, stop.clone())?;
    }

    let mut terminal = ratatui::init();
    release_mouse_on_panic();
    execute!(io::stdout(), EnableMouseCapture)?;
    let run = || run(&mut terminal, &mut app, &mut keeper, notices, &stop, args.half_blocks);
    let (result, rescued) = match panic::catch_unwind(AssertUnwindSafe(run)) {
        Ok(result) => {
            // First, because the terminal may be gone
            let rescued = keeper.leave(&app);
            let _ = execute!(io::stdout(), DisableMouseCapture);
            let _ = ratatui::try_restore();
            (result, rescued)
        }
        // The hooks have put the terminal back and said what happened
        Err(_) => (
            Err(io::Error::other("grooveterm crashed. That is a bug in the program.")),
            rescue(&app, place.as_deref()),
        ),
    };
    // The sound has to end before MIDI does, or the last notes would hang
    drop(app);
    if let Some(text) = rescued {
        let _ = writeln!(io::stderr(), "{text}");
    }
    // Without a terminal nothing can be drawn, that is no mistake after a signal
    if stop.load(Relaxed) { Ok(()) } else { result }
}

/// The hook of ratatui leaves the screen, but knows nothing about the mouse. Without this every
/// movement of the mouse would type into the shell after a crash.
fn release_mouse_on_panic() {
    let hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = execute!(io::stdout(), DisableMouseCapture);
        hook(info);
    }));
}

/// After a crash the session file stays as it is, since what is in memory may be what broke. That
/// goes into a file next to it, unless both are the same. Returns what to tell the user.
fn rescue(app: &App, path: Option<&Path>) -> Option<String> {
    let text = app.session();
    if path.is_some_and(|p| fs::read(p).is_ok_and(|saved| saved == text.as_bytes())) {
        return None;
    }
    Some(match files::rescue_session(path, &text) {
        Some(copy) => format!(
            "Your session as it was then is in {copy}. To go on with it:\n\n    \
             grooveterm --session '{copy}'\n",
            copy = copy.display()
        ),
        None => format!("The session could not be saved anywhere. Here it is:\n\n{text}"),
    })
}

/// Terminals have no reliable way to tell. Most of those that can say so in `COLORTERM`.
fn has_true_colour(variable: impl Fn(&str) -> Option<String>) -> bool {
    variable("COLORTERM").is_some_and(|v| v == "truecolor" || v == "24bit")
        || variable("TERM").is_some_and(|v| v.ends_with("-direct"))
}

const RENDER_RATE: u32 = 48000;
/// 100 minutes at the slowest tempo
const MAX_BARS: u32 = 999;

fn run(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    keeper: &mut Keeper,
    mut notices: VecDeque<String>,
    stop: &AtomicBool,
    half_blocks: bool,
) -> io::Result<()> {
    let start = Instant::now();
    let mut listener = input::Listener::start();
    // The last key was a q that could not save
    let mut refused = false;
    let mut warning = String::new();
    let no_colour = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    while !stop.load(Relaxed) {
        app.sync(start.elapsed());
        keeper.tick(app, start.elapsed());
        if app.message.is_empty() || app.message == warning {
            app.message = notices.pop_front().unwrap_or_else(|| {
                warning = keeper.warning().unwrap_or_default();
                warning.clone()
            });
        }
        terminal.draw(|frame| {
            rack::draw(app, frame.buffer_mut());
            if half_blocks {
                panelkit::replace_sextants(frame.buffer_mut());
            }
            if no_colour {
                let theme = app.skin.theme();
                let papers = [theme.accent, theme.ink, panelkit::YELLOW];
                panelkit::remove_colours(frame.buffer_mut(), &papers);
            }
        })?;

        let wait = Duration::from_millis(if app.playback.running { 25 } else { 100 });
        for event in listener.events(wait)? {
            app.sync(start.elapsed());
            let is_key = matches!(event, Event::Key(_));
            if input::handle(app, event) {
                app.message = keeper.save(app);
            }
            refused &= app.quit || !is_key;
        }
        if app.quit {
            match keeper.close(app) {
                Err(why) if !refused => {
                    app.message = why;
                    app.quit = false;
                    refused = true;
                }
                _ => break,
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_write_to_the_device_names_the_backup() {
        let said = after_backup("the TD-3 refused the pattern", Path::new("songs/td3-1A1-5.syx"));
        assert_eq!(said, "the TD-3 refused the pattern. The old pattern is in songs/td3-1A1-5.syx.");
    }

    #[test]
    fn a_crash_keeps_what_the_file_does_not_hold() {
        let dir = files::tests::folder("crash");
        let path = dir.join("s.toml");
        let mut app = App::new(Song::default(), 1);
        fs::write(&path, app.session()).unwrap();
        assert_eq!(rescue(&app, Some(&path)), None);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);

        let saved = app.session();
        app.song.knobs[rack::controls::CUTOFF] += 1;
        let said = rescue(&app, Some(&path)).unwrap();
        let copy = fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).find(|p| *p != path).unwrap();
        assert!(said.contains(&format!("grooveterm --session '{}'", copy.display())), "{said}");
        assert_eq!(fs::read_to_string(copy).unwrap(), app.session());
        assert_eq!(fs::read_to_string(path).unwrap(), saved);
    }

    #[test]
    fn stems_get_their_names_from_the_mix() {
        assert_eq!(stem(Path::new("a/out.wav"), "bass"), Path::new("a/out-bass.wav"));
        assert_eq!(stem(Path::new("out.take.wav"), "drums"), Path::new("out.take-drums.wav"));
        assert_eq!(stem(Path::new("out"), "bass"), Path::new("out-bass"));
    }

    #[test]
    fn true_colour_is_read_from_the_environment() {
        let with = |name: &'static str, value: &'static str| {
            has_true_colour(move |n| (n == name).then(|| value.to_string()))
        };
        assert!(with("COLORTERM", "truecolor") && with("COLORTERM", "24bit") && with("TERM", "xterm-direct"));
        assert!(!with("COLORTERM", "") && !with("TERM", "xterm-256color"));
    }
}
