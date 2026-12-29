# grooveterm

A 303 and a 606 in your terminal: a bassline and a drum machine. The bassline has the controls of a modded
303, the drums those of a 606 with a few mods. Both run on one clock, `0` brings the other one to
the front.

[![The panels while a pattern plays](docs/demo/demo.jpg)](docs/demo/demo.mp4)

A click on the picture opens the video, with sound.

## Install

This is an alpha. Get the program for macOS or Linux from the
[releases](https://github.com/konstantindenerz/grooveterm/releases), unpack it and run `./grooveterm`.
It is not signed, so macOS may refuse a download from the browser. This allows it:

    xattr -d com.apple.quarantine grooveterm

Or build it with Rust. Linux needs the ALSA headers for that, `libasound2-dev` on Debian and Ubuntu.

    cargo install --git https://github.com/konstantindenerz/grooveterm grooveterm

From a checkout, `cargo run --release` starts it.

Needs a terminal with true colour. The panels fill the screen: from 136x34 on with both machines,
from 112x34 with one, and from 80x24 with lines in place of knobs. Blocks and emblems use the Unicode 13 sextants. If they show up as boxes,
start with `--half-blocks`.

## Keys

| | |
|---|---|
| `0` | other machine |
| `1`-`9` | section |
| `f` | jump to any control |
| arrows or `hjkl` | move and turn, with Shift by 10 |
| `Space` | run, stop |
| `i` | play notes or drums with the letter keys |
| `i`, then up and down | lock a knob to a step, or record it while running |
| `(` `)` `%` | last step, triplets, among the steps |
| `z` `Z` | undo, redo |
| `M` | mute the other machine |
| `F1`-`F8` | mute a drum, or `,` and a pad letter |
| `[` `]` | turn the pinned knob, `P` pins another one |
| `<` `>` | pattern of the other machine |
| `T` | themes, with `v` `D` `b` as short cuts for look, dark mode and emblem |
| `?` | everything else |

The mouse works too.

## Themes

A case is a TOML file, see `crates/rack/themes` for the built in ones. Copy one to
`~/.config/grooveterm/themes/`, change its name and colours, and it shows up in the picker.

## Session

Saved on quit to `~/.config/grooveterm/session.toml`. Patterns are plain text:

    0^as    semitone, ^ or _ for the octave, a accent, s slide
    -       rest
    ~       tie

`lengths`, `triplets` and `[[bassline.locks]]` hold the last steps, the triplet patterns and the knobs
of single steps.

`--render out.wav --bars 8` writes the session to a file.

## MIDI

`--midi-list` shows the ports. `--midi-out td-3` sends notes and clock, `--midi-in PORT` plays notes
and follows a clock. `--td3-read 1A1 3` copies a pattern from a TD-3, `--td3-write 3 1A1` replaces one
there and keeps a copy of the old one. None of this has been tried with real devices yet. See `--help`.

## Code

- `crates/panelkit`: knobs, switches, keys and displays as ratatui widgets, knows nothing of music
- `crates/rack`: both machines, sequencer, sound and panels, without terminal or sound card
- `src`: the terminal program
- `crates/web`: the same machines in a browser page. `crates/web/build.sh` writes it to `target/web`,
  it needs the `wasm32-unknown-unknown` target
- `docs`: requirements and decision records

## Sound

The bassline is a saw or square into a diode ladder, the drums are ringing resonators, square waves
and noise. No samples. The model is checked by measurement against Open303 and published values of
the TR-606, see [the record](docs/adr/0022-sound-checked-against-references.md). The mods follow
Robin Whittle's Devil Fish. Notices are in `THIRD_PARTY.md`.

## Licence

MIT, see `LICENSE`.
