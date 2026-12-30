# 32. A fuzz pedal as the last position of MUFFLER

Status: Accepted
Date: 2026-12-30

## Context

The tutorial should end in dark, distorted acid as it was played in the nineties. A common way there was
to run the 303 through a guitar pedal. DRIVE sits in front of the filter, so it covers the whistle. The two MUFFLER positions
sit after it, but clip softly and take the top off.

## Decision

- MUFFLER gets a third position: bass cut at 500 Hz, hard clipping that is not symmetrical, a low pass at
  5.2 kHz, a high pass at the output against rumble, and a little clean bottom end past the clipping.
- It is off at the start, so nothing that exists sounds different.
- The tutorial track uses it: the riff and beat of Confusion by New Order, in G sharp minor at 136 BPM.

## Alternatives considered

- **More DRIVE**: gets dull and loses the whistle.
- **A section of its own with knobs**: the panel has no room for it, and one good setting is enough.
- **Bass cut at 160 Hz**: the lowest tone ruled the clipping, and an open filter sounded thin.

## Consequences

- The type and settings of the original pedal are not known. Gain and bass were set by
  measuring a distorted 303 on a record.
