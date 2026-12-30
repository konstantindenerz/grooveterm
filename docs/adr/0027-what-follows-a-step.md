# 27. A step looks at what really follows it

Status: Accepted
Date: 2026-12-30

## Context

Whether a note is held depends on the next step. At the end of a pattern the sequencer looked at
step 1 of the same pattern, even if a chain or a queued pattern went on with another one. Slides were
lost there, ties stayed silent, and the first note of the next pattern could be missing. A note
lasted 55 percent of a step without shuffle, which is longer than a step that strong shuffle makes
short. The next note then cut it off with a click. And two patterns of different length only came
back together with stop and run.

## Decision

- One function tells which pattern follows, from track mode, chain and queue. It is used to look
  ahead and to change the pattern.
- The sequencer looks ahead again whenever the song, the queue or the next bar changes. A change just
  before the end still counts. If the note has already ended by then, a slide strikes the next note and
  a tie stays silent, because there is nothing left to hold.
- A note that is not held lasts 55 percent of its real step, shuffle included. The end is a position
  in beats and follows changes of tempo and shuffle.
- A slide counts until the note ends, also through ties: `0s ~ 12` glides to the 12.
- Stop ends every note and forgets that it was held. The first note after it is always struck, also
  after a MIDI continue or with a key still down on another device.
- `Realign` starts both machines over at the next bar of four beats, counted from the start. A
  pattern that is cut short counts as ended, so its chain moves on and its queued pattern starts.

## Sources

That a 303 glides out of a tied note is only known here from second hand. A short web search on
2026-12-30 found no service manual and no recording that shows it, only emulators and forum posts.
It fits the way a 303 is programmed, where ties have no pitch and no slide of their own. To be checked
with a real device.

## Alternatives considered

- **Look ahead once at the start of the last step**: simpler, but wrong for everything queued during
  that step.
- **Cap the note at the length of a shuffled step**: leaves long steps as they were, but the ratio
  of sound to silence would then differ between long and short steps.
- **Realign at once**: closer to the key press, but breaks the beat.
- **Leave chains where they are on a realign**: a cut pattern would start again, and track mode would
  fall behind by one pattern.

## Consequences

- With shuffle, notes on the beat are a little longer than before and notes off the beat a little
  shorter, about 7 percent of a step at the start value of 12. Without shuffle nothing changes.
- Sessions with `0s ~ 12` or with slides and ties at the end of a pattern sound different.
- Measured in front of a note at shuffle 60 and 128 beats per minute, the note before is down to -60
  instead of -17 dBFS. At 240 beats per minute it is -38 instead of -15 dBFS.
- Realigning keeps the clock for other devices even, since it happens on the beat.
