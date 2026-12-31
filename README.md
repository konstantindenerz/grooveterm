<img src="crates/web/page/icon.svg" width="96" alt="">

# grooveterm

Acid bassline and drum machine for your terminal.

![grooveterm starts in a terminal, turns into a 3D machine for a moment and quits back to the prompt](https://github.com/konstantindenerz/grooveterm/raw/media/grooveterm-loop.webp)

### A track in 51 seconds

One bassline, then drums, then the filter opens. The case is a 3D model, the panel on it is the real program.

https://github.com/user-attachments/assets/1afc4225-02d8-44a9-9e57-dc7730660731

**[Play it in your browser](https://konstantin-denerz.com/grooveterm/)**

Bass 3 plays the acid line, Drum 6 plays the beat, and each has its own 16 step sequencer.

- Accents and slides, a filter that whistles, and a fuzz pedal after it
- 8 patterns per machine that you can chain, with triplets and odd lengths
- Parameter locks: sweep CUTOFF in write mode while the pattern runs, and the steps remember it
- MIDI notes and clock, in and out

You can play all of it from the keyboard, or use the mouse. It's written in Rust and doesn't use samples.

## Tutorial

[![The tutorial with the CUTOFF and RESO knobs and a 3D view of the sound](docs/tutorial.webp)](https://konstantin-denerz.com/grooveterm/acid.html)

[Build an acid track](https://konstantin-denerz.com/grooveterm/acid.html) in your browser. You start with one
note and end up with "Confusion" by New Order, the version from the club scene in Blade.

The [guide](https://konstantin-denerz.com/grooveterm/guide.html) shows you around the panel and explains the knobs.

## Install

Download a build for macOS or Linux from the
[releases page](https://github.com/konstantindenerz/grooveterm/releases), unpack it and run `./grooveterm`.

The macOS builds aren't signed. If your Mac won't open it, run this once:

    xattr -d com.apple.quarantine grooveterm

Or build it with Cargo. On Debian and Ubuntu, install `libasound2-dev` first.

    cargo install --git https://github.com/konstantindenerz/grooveterm grooveterm

Your terminal needs true colour and at least 80x24 characters. From 136x34 up you see both machines at once.
If the knobs show up as empty boxes, start it with `--half-blocks`.

## Keys

| Key | What it does |
|---|---|
| `Space` | run, stop |
| `0` | switch between bassline and drums |
| `1`–`9` | jump to a section |
| `f` | jump to any knob |
| arrows | select and turn |
| `i` | write mode, letter keys play notes or drums |
| `z` | undo |
| `T` | themes |
| `?` | all the other keys |

Your session is saved while you play. To export it as a WAV file, run `grooveterm --render out.wav --bars 8`.
Add `--bits 24` for 24 bits and `--stems` to get the bassline and the drums as files of their own.

To play through another sound device, pick it with `--audio-device`. `--midi-list` shows the names.

## MIDI

    grooveterm --midi-list        # show the ports and the sound devices
    grooveterm --midi-out td-3    # send notes and clock

You can also copy patterns to and from a Behringer TD-3, see `--help`. I haven't tried MIDI with real
hardware yet, so if you do, [let me know](https://github.com/konstantindenerz/grooveterm/issues) how it goes.

## Credits

The sound engine builds on [Open303](https://github.com/RobinSchmidt/Open303) by Robin Schmidt and
[Phosphor](https://github.com/joshjetson/phosphor) by Josh Jetson, both [MIT licensed](THIRD_PARTY.md). The
mods follow Robin Whittle's Devil Fish. I tuned the sound against recordings of an x0xb0x, a TR-606 and an RD-6.

Inspired by the Roland TB-303 and TR-606. grooveterm is an independent project, not affiliated with or
endorsed by Roland. Product names belong to their owners and are only used for comparison.

## License

[MIT](LICENSE)
