# grooveterm

A 303 and a 606 in your terminal.

https://github.com/user-attachments/assets/6b973733-8f20-4cab-afa8-0b7e48ad28bf

**[Play it in your browser](https://konstantin-denerz.com/grooveterm/)**, nothing to install. The
[guide](https://konstantin-denerz.com/grooveterm/guide.html) explains the panel while you play. If the
video doesn't load, [watch it here](https://konstantin-denerz.com/grooveterm/demo.mp4).

- **Bassline**: saw or square into a diode ladder filter, with accents, slides and Devil Fish style
  mods such as filter drive, separate accent decay and a sub oscillator
- **Drums**: the seven voices of a 606, plus a clap and distortion
- **Sequencer**: 16 steps, 8 patterns per machine, pattern chains, triplets and odd pattern lengths
- **Parameter locks**: turn a knob while the pattern runs and every step remembers it
- **MIDI**: clock and notes in and out, and pattern transfer to and from a Behringer TD-3
- **Made for the keyboard**: every section and every knob is a key or two away. The mouse works too

No samples, no plugins, no config needed. Written in Rust.

## Install

Grab a build for macOS or Linux from the
[releases page](https://github.com/konstantindenerz/grooveterm/releases), unpack it and run:

    ./grooveterm

The macOS builds aren't signed. If your Mac refuses to open it, run this once:

    xattr -d com.apple.quarantine grooveterm

Got Rust? Then this works as well. On Debian and Ubuntu, install `libasound2-dev` first.

    cargo install --git https://github.com/konstantindenerz/grooveterm grooveterm

You need a terminal with true colour and at least 80x24 characters. From 136x34 up you see both
machines at once. If the knobs show up as empty boxes, start it with `--half-blocks`.

## Your first acid line

1. Press `Space`. The pattern starts.
2. Turn CUTOFF with `↑` and `↓`, and RESO with `[` and `]`.
3. For the chirp, keep RESO above 85 and ENVELOPE high, then sweep CUTOFF slowly.
4. Press `0` to bring the drums to the front, and `F1` to `F8` to mute single voices.
5. Press `0` again to go back to the bassline, then `i`, and play notes on the letter keys. `Esc` gets
   you out.

## Keys

| Key | What it does |
|---|---|
| `Space` | run, stop |
| `0` | switch between bassline and drums |
| `1`–`9` | jump to a section |
| `f` | jump to any knob |
| arrows or `hjkl` | select and turn, hold Shift for steps of 10 |
| `[` `]` | turn the pinned knob, `P` pins the selected one |
| `i` | write mode: play notes or drums, `↑` `↓` lock a knob to a step |
| `(` `)` `%` | pattern length and triplets, in the steps section |
| `<` `>` | previous or next pattern on the other machine |
| `F1`–`F8`, `M` | mute a drum, mute the other machine |
| `z` `Z` | undo, redo |
| `T` | themes |
| `?` | all keys |
| `q` | save and quit, press it twice while running |

## MIDI

    grooveterm --midi-list                 # show the ports
    grooveterm --midi-out td-3             # send notes and clock
    grooveterm --midi-in PORT              # play notes and follow a clock

Copy TD-3 pattern 1A1 to pattern 3 and back. The one on the TD-3 is backed up before it's replaced:

    grooveterm --midi-in td-3 --midi-out td-3 --td3-read 1A1 3
    grooveterm --midi-in td-3 --midi-out td-3 --td3-write 3 1A1

See `--help` for channels and clock settings.

## Sessions and themes

Your session is saved on quit to `~/.config/grooveterm/session.toml`. It's plain text, and so are the
patterns: `0^as` is a C, one octave up, with accent and slide. `-` is a rest, `~` a tie.

To export audio, run `grooveterm --render out.wav --bars 8`.

For a theme of your own, copy one from [`crates/rack/themes`](crates/rack/themes) to
`~/.config/grooveterm/themes/` and change the name and colours. It shows up under `T`.

## How close is it to the real thing?

The filter, accents and slides were measured against
[Open303](https://github.com/RobinSchmidt/Open303), the drums against published values of the TR-606.
They haven't been compared with real machines yet.
[This record](docs/adr/0022-sound-checked-against-references.md) has the numbers and what's still open.

## For developers

| | |
|---|---|
| [`crates/panelkit`](crates/panelkit) | knobs, switches, keys and displays as [ratatui](https://ratatui.rs) widgets, no music inside |
| [`crates/rack`](crates/rack) | both machines, sequencer, sound engine and panels, no terminal or sound card |
| [`src`](src) | the terminal app: audio, MIDI, files, input |
| [`crates/web`](crates/web) | the same machines [in the browser](https://konstantin-denerz.com/grooveterm/), as WebAssembly |
| [`docs/adr`](docs/adr) | why things are the way they are |

    cargo run --release
    cargo test

## Credits

The sound engine builds on work from Open303 by Robin Schmidt and from Phosphor, both under the MIT
License. The mods follow Robin Whittle's Devil Fish. See [THIRD_PARTY.md](THIRD_PARTY.md).

## License

[MIT](LICENSE)
