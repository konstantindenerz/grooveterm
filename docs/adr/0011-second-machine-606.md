# 11. A 606 as the second machine

Status: Accepted. Level and voices were reworked in [22](0022-sound-checked-against-references.md)
and [25](0025-drums-fitted-to-recordings.md)
Date: 2026-12-29

## Context

A drum machine like the RD-6 should run in the same window. The RD-6 follows the TR-606. The 808
and 909 correspond to the RD-8 and RD-9. The machine not in use should shrink to a small preview at
its side.

## Decision

- Eight voices plus accent with the controls of the RD-6, including clap and distortion, and five
  mods the hardware does not have: bass drum tune and decay, snappy, tom tune, hat decay.
- Bassline always on the left, drums always on the right. The machine in front gets the space, the
  other one keeps running in a narrow view with pattern, position and main levels.
- `0` swaps them. `M` mutes the one in the background.
- One clock with shared tempo and shuffle. Patterns and tracks are separate.
- Numbers mean the same on both where possible: mods, clock, output, steps, pattern, track.

## Alternatives considered

- **808 or 909 first**: possible later as other sets of voices. The 606 is the usual partner of the
  303.
- **Both at full size**: needs more than 220 columns.
- **Two separate programs**: would need a clock between them.

## Consequences

- Both machines together need 136 columns. Below that only the one in front is shown.
- At the start values the bassline is about 7 dB quieter than the drums. Corrected later.
- The drum voices are modelled freely, not from the component values of the hardware. This
  changed later, first to the component values and then to recordings.
