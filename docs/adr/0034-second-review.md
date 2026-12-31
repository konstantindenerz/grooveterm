# 34. What the second review changed, and what it left

Status: Accepted
Date: 2026-12-31

## Context

A second review looked at the program as a musician, a developer and a designer would. The code was
in good shape. What it found was felt while playing: notes played by hand landed a step late when
the sound device was slow, the browser answered a key a tenth of a second later, and the MIDI clock
lost its place after a stop and start. It also found keys that meant different things in different
sections.

By then films of the panel existed. Whatever was changed must not change the picture, or the films
would have to be made again.

## Decision

**The picture stays**

- Layout, key bar, info line and the themes window are as they were. Only the help window changed.
- New keys get no place in the key bar. `quiet` in `keymap.rs` binds a key that works and is only
  named in the list of all keys.
- `tests/visual` compares pictures of the pages with Playwright: the panel in three sizes, all
  cases and looks, the states of the film, the guide and the tutorial. One test plays what the film
  in the README plays, on a clock that only moves when told to, and compares the panel while the
  machines run. The first pictures were taken before anything else was changed. After all changes
  the only ones that differed were the help windows, the list of keys in the guide, and the trace
  of the scope in one moment of the film, because a turn of a knob is now heard sooner.
- The panel is drawn by the same code in the terminal, so these pictures guard it too.

**Keys**

- `a` and `s` stay accent and slide on a bassline step, with their labels. `v` and `b` do the same
  there, as in write mode, where `a` and `s` are piano keys. `v` and `b` no longer change look and
  emblem everywhere; both are in the themes window. This changes record 28, which gave `v` and `b`
  to write mode alone.
- In the drum steps `x` switches off one step, as it sets one rest on the bassline. It used to
  clear the row without saying so.
- `↑↓` on a step work on the pitch as a whole and carry it through the octaves. The high C key is
  only used at the very top. A step that holds it lower down sounds and shows as before.
- A second `?` lists the keys of every section, from the same tables as the key bar.
- Undo and redo compare the song before and after and say what came back.

**What is heard, not what is computed**

- The audio callback notes each change of position with the time it will be heard, in a second
  ring buffer. The interface takes them out as their time comes. The running light and the step a
  note played by hand lands on follow from that. The browser already did this.
- cpal reports the latency of the device on macOS, including Bluetooth, so there is no option to
  set it by hand. On ALSA it is the delay ALSA reports.

**MIDI**

- A start or continue lets the follower take the next pulse as a new beginning for the phase and
  keeps the tempo it learned. A master that pauses its clock while stopped used to leave the
  pattern up to three sixteenths ahead.
- Two pulses in a row that look lost and came clearly late are a slower tempo, not lost pulses.
- All Notes Off and All Sound Off release the keys of the bassline. The clock pulse of a step goes
  out before its notes, which matters on a DIN cable.

**Sound devices and export**

- The device and its block length can be chosen. The stream is built for the kind of samples the
  device takes, not only for float.
- The export rounds, writes 16 or 24 bits, and can write each machine alone. Each stem passes the
  limiter alone, so the two do not add up exactly to the mix.

**Browser**

- The sound stays on the main thread. Blocks are 512 samples instead of 2048 and queued 40 ms
  ahead instead of 120. Each late block adds 20 ms, up to the 120 ms of before, so a slow machine
  is no worse off. Nothing is rendered while the machines are stopped and silent, and the panel is
  only drawn when something changed.
- The tutorial hands its track to the full panel and asks before it replaces a session.
- Escape twice gives the keyboard to the links above the panel, since Tab belongs to the program.

## Alternatives considered

- **An AudioWorklet for the browser**: the right place for the sound, but it needs a second copy
  of the program in the worklet and breaks the way the film is recorded, which replaces the clock
  and the sound of the page. Smaller blocks gave two thirds of the gain for a few lines.
- **`v` and `b` for accent and slide everywhere, `a` and `s` gone**: one pair of keys instead of
  two, but `a` and `s` are easier to remember and their labels are in the films.
- **A label for every new key**: honest, but it changes the key bar.
- **Song position from MIDI**: still left out, as in record 20.
- **Rebuilding the stream when the sound device is lost**: left out. The message now says that the
  program has to be started again.
- **Rejecting a session with unknown keys**, as themes do: a session written by a newer version
  would no longer open. The keys are named instead.

## Consequences

- Left for later, because they change the picture: transposing and rotating a pattern, swing in
  percent and tap tempo, the open hats of the tutorial that are choked by closed ones on the same
  step, the faded edge of the tutorial, and the names of the links on the three pages.
- The pictures in `tests/visual/shots` are 9 MB and only exist for macOS, because text is drawn
  differently on each system. They do not run in CI. A change that is meant to be seen needs
  `npm run update` there and adds its pictures to the repository once more.
- `crates/web/test.mjs` checks the behaviour of the pages in a headless Chrome: delay of the
  sound, silence while stopped, the way out with Escape, the hand-over of the tutorial.
- Nothing here was tried with MIDI hardware, on Linux or on a real phone, and nothing was listened
  to. The clock is covered by tests of the engine and by virtual ports on macOS.
