# 25. Fit the drums to recordings of a 606 and an RD-6

Status: Accepted
Date: 2026-12-30

## Context

The drums followed the parts in the TR-606 service notes, and what the schematic leaves open was chosen
by hand. Four sets of single hits, two from a TR-606 and two from an RD-6, agree with each other and not
with that. The snare was ten semitones too high and the high tom six, the skins rang twice as long,
cymbal and hats were too dark. Clap and snare were also quieter at 96 kHz.

## Decision

- Pitch, decay and colour come from the recordings where they agree. The structure, the bass drum and
  most filters stay as the schematic has them.
- Start values at 48 kHz. Pitch is taken 20 to 120 ms after the hit, decay is the time from the loudest
  5 ms until the sound is 20 dB quieter, colour is the middle of the spectrum in the first half second.

| | before | after | recordings |
|---|---|---|---|
| Bass drum | 60 Hz, 143 ms | 59 Hz, 69 ms | 57–60 Hz, 66–75 ms |
| Snare | 358 Hz, 137 ms | 204 Hz, 55 ms | 201–208 Hz, 47–78 ms |
| Low tom | 151 Hz, 226 ms | 139 Hz, 98 ms | 134–143 Hz, 94–103 ms |
| High tom | 301 Hz, 180 ms | 210 Hz, 71 ms | 205–218 Hz, 63–78 ms |
| Open hat | 6.3 kHz, 294 ms | 8.4 kHz, 519 ms | 7.8–9.4 kHz, 451–1303 ms |
| Cymbal | 4.6 kHz | 7.9 kHz | 7.5–8.7 kHz |

- BD DECAY starts at 14 instead of 42 and keeps its range, so the long bass drum is still there.
- The toms get no decay knob. Neither machine has one, and the fixed times are now right.
- A closed hat on the same step shortens the open one. One TR-606 set has this combination as a sound of
  its own, and it is as short as the closed hat alone. The start patterns and the dice therefore no longer
  put both on one step.
- Noise and times no longer depend on the sample rate. The tests check 44.1, 48 and 96 kHz.
- The distortion runs at four times the sample rate. What folds back from a 6.1 kHz tone at full DRIVE
  drops from -14 to -59 dB.

## Alternatives considered

- **Keep the values from the schematic**: easy to justify, but no recording sounds like that. For the toms
  Phosphor itself says that the schematic does not settle the pitch.
- **A decay knob for the toms**: a sixth knob would take space from the five in MODS, and TOMS
  and TOM TUNE already shape them. Possible later if somebody misses the long toms.
- **Fit the six metal oscillators as well**: every machine has its own set, one RD-6 roughly from 285 to
  690 Hz. The present 245 to 619 Hz are close enough.

## Consequences

- Old sessions load. They keep their own BD TUNE and BD DECAY and so their long bass drum, but all other
  drums sound different. Where they have both hats on one step, the open one is now short.
- Cymbals differ a lot between the recordings, from 78 to 1121 ms. The length here, 318 ms, is a choice.
- The recordings are single hits of unknown level settings. The balance between the voices is still set by
  hand. The clap was not fitted, it rings longer than on the RD-6.
- At 96 kHz the hats are about 1 dB louder and slightly brighter than at 48 kHz.
