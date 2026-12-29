# 303-clone

An acid bassline and a drum machine in the terminal. The bassline has the controls of a modded
303, the drums those of a 606 with a few mods. Both run on one clock, `0` brings the other one to
the front.

    cargo run --release

Needs a terminal with true colour and 112x34 characters. From 136 columns on, the machine in the
background stays visible. Blocks and badges use the Unicode 13 sextants. If they show up as boxes,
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
| `z` `Z` | undo, redo |
| `M` | mute the other machine |
| `v` `T` `D` `b` | look, case, dark mode, badge |
| `?` | everything else |

The mouse works too.

## Session

Saved on quit to `~/.config/303-clone/session.toml`. Patterns are plain text:

    0^as    semitone, ^ or _ for the octave, a accent, s slide
    -       rest
    ~       tie

`--render out.wav --bars 8` writes the session to a file.

## Sound

The bassline is a saw or square into a four pole ladder with feedback, the drums are ringing
sines, square waves and noise. No samples. The mods follow Robin Whittle's Devil Fish.
