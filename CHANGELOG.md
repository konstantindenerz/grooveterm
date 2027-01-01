# Changelog

## Unreleased

Browser:

- On a phone, the links of all three pages are in a menu. The tutorial showed none of them there
  and the guide only one
- On a phone, the chapters of the tutorial are a list with their titles instead of eleven numbers
  too small to tap
- The links above the panel no longer run off the edge of a phone, or of a tablet in the guide
- The tutorial says what the four settings of MUFFLER do, why it has that name and which key leads
  to it. Distortion and fuzz are in the glossary
- The icon of the tab wears the case: silver, yellow or lilac with a light one, amber with a dark
  one. So does the icon a phone puts on its home screen. Safari may only show it after a reload

## 0.1.0-alpha.4

Mostly fixes. The panel looks the same as in alpha.3, and the help has a second page.

Playing:

- The running light and the notes you play by hand are in time with what you hear. Over Bluetooth
  headphones, notes used to land a step late
- `↑↓` on a bassline step walk through all three octaves instead of stopping at C
- In the drum steps `x` switches off the step under the cursor. `c` still clears the row and now says so
- `v` and `b` set accent and slide on a bassline step, as they do in write mode. Look and emblem are
  only in the themes (`T`) now, `D` still toggles dark mode
- A second `?` lists the keys of every section
- Undo and redo say what came back
- The note about a waiting pattern goes away once that pattern plays

MIDI:

- After Stop and Start from a master that pauses its clock, the pattern no longer runs up to three
  sixteenths ahead
- A clock that suddenly slows down by a fifth to a third is followed, and a tempo jump no longer
  shows "MIDI clock is gone"
- All Notes Off and All Sound Off release held bassline keys
- The clock pulse of a step is sent before its notes
- `--help` lists the drum notes

Sound and export:

- `--audio-device` picks the sound device and `--buffer` its block length. `--midi-list` lists the
  devices too
- Sound devices that only take whole-number samples play. I couldn't test this on Linux
- `--render` rounds instead of cutting off, says what it wrote, and takes `--bits 24` and `--stems`.
  `--bars` has to be 1 to 999
- Muting a machine fades over the same time at any sample rate

Browser:

- A key is heard after about 45 ms instead of 130, and a stopped panel no longer computes sound or
  redraws
- "Open the full panel" at the end of the tutorial takes your track along
- Escape twice moves the keyboard from the panel to the links above it
- AltGr characters such as `[ ]` work on Windows
- The wheel and the trackpad turn a knob by how far you scroll
- A phone held upright gets a hint to turn it sideways
- The last step of the tour no longer starts in write mode, and PgDn on the last chapter of the
  tutorial no longer resets it

Safety:

- After a crash the mouse is released and the unsaved session is kept in a file next to the session
- Keys in the session file that are not known are named when it is opened
- A failed `--td3-write` names the backup of the old pattern
- With `NO_COLOR` the loaded pattern and the cursor look different

## 0.1.0-alpha.3

Mostly the panel. The bassline sounds the same as in alpha.2, and old sessions load.

Panel:

- Laid out like a TD-3-MO. SLIDE is called SLIDE TIME, MUFFLER and ACCENT sit next to VOLUME
- New section 5, MODS II: SLIDE TIME, SWEEP SPD, ACC SWEEP and FILTER FM
- The keys show the step under the cursor and no longer jump along with the pattern
- Lamps that are off are rings, so you can tell them apart on the yellow and the C64 case too
- `NO_COLOR` no longer hides the cursor

Keys and mouse:

- `←→` picks a control, `↑↓` turns it. The switches in SELECT used to do the opposite
- The arrows reach ACCENT now
- `Ctrl+Z` and `Ctrl+Y` for undo and redo, also while the letters play notes
- Keys in the key bar and in the help can be clicked. Click a drum's name to pick it, its lamp to mute it
- Option+`q` no longer quits

Fixed:

- `--render` let a muted machine through for a moment at the start
- In the browser, `f` and `q` jumps to TEMPO

## 0.1.0-alpha.2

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
- The program runs [in the browser](https://konstantin-denerz.com/grooveterm/) now, with a
  [tutorial](https://konstantin-denerz.com/grooveterm/acid.html) that builds Confusion by New Order and a
  [guide](https://konstantin-denerz.com/grooveterm/guide.html) to the panel
- An evil smiley with fangs for the panel. `b` goes through the emblems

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
