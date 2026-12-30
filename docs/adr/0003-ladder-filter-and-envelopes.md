# 3. Ladder filter and exponential envelopes

Status: Accepted. The gaps below were closed in [22](0022-sound-checked-against-references.md)
Date: 2026-12-29

## Context

The first draft did not chirp the way a TD-3 does. The chirp is a resonance peak that falls
quickly through the harmonics. The draft had a simplified filter and linear envelopes, which
produced no such peak. Too much drive hid what was left of it.

## Decision

- Four pole ladder with saturation in the feedback path. The feedback is solved within the sample
  instead of using the previous output. The output mixes three and four poles.
- Twice oversampled, four times since [26](0026-bassline-fitted-to-an-x0xb0x.md), band limited steps in the oscillator.
- Exponential envelopes for filter and volume.
- A model of the accent capacitor: it charges from the envelope and drains slowly, so accents in a
  row climb.

## Alternatives considered

- **Keep the simple filter and raise the resonance**: does not fix the shape of the sweep.
- **Full circuit simulation**: more work and more load, with no recordings to check it against.

## Consequences

- In the draft, the resonance peak of the start sound falls from about 3.95 kHz (7.6 kHz with
  accent) to about 400 Hz in roughly 0.25 to 0.3 s.
- DRIVE at 70 to 75 or a low RESO hides the chirp. The start values and the help text of DRIVE
  take that into account.
- Known gaps from a later review: an accent on a slid note has no effect, the cutoff moves in
  audible steps, and RESO does not control the accent sweep as strongly as on the hardware. They
  were planned when this was written.
