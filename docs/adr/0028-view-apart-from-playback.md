# 28. The pattern in view can differ from the one that plays

Status: Accepted
Date: 2026-12-30

## Context

A review of the first version found that the screen always showed the pattern that sounded. The next
one could only be copied, pasted or rolled while running, not written. Notes on the letter keys went
to the cursor even while the pattern ran, although drums were recorded in time. A line with accents
and slides took a second pass, a new note took over the octave, accent and slide that was hidden
under a rest, and in write mode a small terminal showed neither the way out nor the help.

## Decision

**View and playback**

- Each machine has a pattern in view and one that plays. Normally the view follows. `F` holds it on
  the pattern it shows and lets it follow again. `e` in the pattern row opens the pattern under the
  cursor and holds it, while the other one plays on. Enter still queues.
- While the view is held, the status line starts with `SHOWS 5  PLAYS 1`, and `▸` marks the playing
  pattern in the row. The running light only shows if the pattern in view is the one that plays. The
  machine in the background always shows what plays.
- Stop ends the hold. The pattern in view stays and is the one that starts next, so what is on the
  screen is what Space plays.

**Letter keys on the bassline**

- Running and following, a note or rest goes to the nearest step, as on the drums. It sounds at once
  and is not struck again when its step comes. Just before the end it belongs to the next pattern.
- Stopped or held, it goes to the cursor, which moves on. `F` therefore also switches between
  recording and step entry in a running pattern. Drum pads only play while the view is held.
- A new note is plain. `v` accents the note just written, `b` slides it and `o` changes its octave.
  After the cursor moved they apply to the step under it. Rests and ties forget all three. Only
  Enter, which switches a note off and on, keeps them.

**Other keys**

- `C` clears the pattern with its locks and keeps length and scale. In the pattern row it clears the
  one under the cursor. Undo brings it back.
- `R` starts both machines over at the next bar. A pattern that does not fit into a bar gets a hint
  when its length or scale changes, with triplets one towards 12 steps.
- In write mode the key bar starts with `Esc` and `?`. The help then lists the keys of that mode and
  returns to it.

## Alternatives considered

- **One hold for both machines**: one state less, but the drums would stop following because the
  bassline is being prepared.
- **Arrows in the pattern row change the view at once**: no extra key, but the running pattern would
  vanish from the screen on the way to another one.
- **Shift with a letter for an accented note**: faster, but gives nothing for slides, and Caps Lock
  would accent everything.
- **Waiting for the step before a recorded note sounds**: no change to the engine, but the keys feel
  late by up to half a step.
- **Cutting triplet patterns to 12 steps on their own**: hides four steps nobody asked to lose, and
  drifting on purpose is a valid groove.

## Consequences

- `F` and `R` belong to the live keys, so Shift and `f` no longer plays a note.
- `v`, `b`, `o`, `F`, `R` and `C` lie on the same keys on German keyboards.
- The other machine has no sign for a held view until it comes to the front.
- A recorded note that is held by ties behind it rings through them.
