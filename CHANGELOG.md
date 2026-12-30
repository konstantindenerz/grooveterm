# Changelog

## Unreleased

Sound:

- Bassline fitted to recordings of an x0xb0x: less boom, more low mids. RESO and DRIVE have new curves,
  and old sessions are converted when they load. Files written by hand need `curves = 2` at the top
- The lower third of DRIVE can be heard, and high DRIVE sounds cleaner
- MUFFLER, DRIVE locks and quick notes no longer click
- MUFFLER has a third position, a fuzz pedal after the filter
- Drums are tuned and timed like recordings of a TR-606 and an RD-6: lower snare and high tom, shorter
  drums, brighter cymbal and hats, longer open hat. Turn BD DECAY up to 42 for the old long kick
- A closed hat on the same step now cuts the open one short
- Drum distortion is cleaner at high DRIVE and no longer clicks when switched
- Clap and snare are as loud at 96 kHz as at 48 kHz

Playing:

- Edit one pattern while another plays, with `e` and `F`
- Record the bassline live. `F` switches to entering notes at the cursor
- Accent, slide and octave right after a note, with `v`, `b` and `o`. New notes start plain
- Clear a pattern with `C`, bring both machines back together with `R`. A pattern that drifts against the
  bar says so
- Help in write mode, and all keys fit at 80x24
- The machines are called Bass 3 and Drum 6 now. The panel shows a large 3 with a wave and a large 6 with
  four beats, and the 6 lights up with the bass drum. Old sessions and themes with `303` still load
- An icon: a prompt that winks
- The tutorial runs on the real panel and teaches both machines, bassline and drums. Back and Next stay in
  one place
- The pedal on MUFFLER 3 is denser and leaves less bass and no rumble
- The tutorial builds Confusion by New Order: square wave, accents, and the pedal after the filter. It plays
  exactly what the panel shows, with no reverb or level correction on top
- On the page a knob turns evenly while you drag it, also past the edge of the panel
- An evil smiley with fangs for the panel. `b` goes through the emblems
- The program runs [in the browser](https://konstantin-denerz.com/grooveterm/), with a
  [guide](https://konstantin-denerz.com/grooveterm/guide.html)

Session:

- Saved while you play, with `Ctrl+S`, and when the window closes
- A folder that can't be written is reported at the start. Your work is kept in another file
- A session changed by another instance is no longer overwritten without asking
- Mutes and accent all are part of the session
- Mistyped steps are reported with their line. They used to turn into a C or a rest
- Linked session files stay links
- A broken theme is skipped, and a missing file after `--session` stops `--render` and the exports

Fixed:

- Slides and ties carry over into the next pattern of a chain or queue, and its first note is no longer
  lost
- `0s ~ 12` glides to the last note instead of striking it again
- No more silent note after a stop in the middle of a slide, or after a slide from a note that ended
- No clicks with strong shuffle. Notes follow the length of their shuffled step
- Stop always gets through, and notes played over MIDI keep their timing
- Changing the sound output on a Mac no longer reports a lost device

## 0.1.0-alpha.1

First public version. Keys, sound and the session file may still change.

- Bassline with the controls of a modded 303, drums of a 606 with a few mods, both on one clock
- Steps with accents, slides, own length and triplets per pattern, and knob positions per step
- Live: mutes, a second knob, patterns of the other machine
- Themes, looks and mouse
- MIDI clock and notes in and out, patterns to and from a TD-3

Known limits:

- MIDI has only been tested with virtual ports, not with real devices.
- The sound was measured against Open303 and published values, not against real machines.
- Tried on a Mac and on a uConsole with Linux. Nothing is built for Windows.
