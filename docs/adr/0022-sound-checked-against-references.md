# 22. Check the sound by measurement against references

Status: Accepted
Date: 2026-12-29

## Context

The first sound model chirped but was tuned without a reference. A review from the point of view of
an acid musician found that an accent on a slid note did nothing, that the cutoff moved in audible
steps, that the bassline was about 7 dB quieter than the drums and that accents hardly depended on
RESO. People who know the hardware will judge the sound first.

## Decision

- Render the same notes with Open303 (MIT) and compare filter slope, resonance, envelopes, accents
  and slides.
- Rebuild the bassline filter as a diode ladder with a high pass in the feedback, and the accent
  as a circuit with the second half of the RESO control.
- Tune the drums to published values of the TR-606 parts.
- Keep the properties that were found missing as tests.

Some of the results, in the order before, after, Open303:

| | before | after | Open303 |
|---|---|---|---|
| Resonance above the bass, RESO 92, 500 Hz | 33 dB | 10 dB | 8 dB |
| the same at 2 kHz | 36 dB | 34 dB | 21 dB |
| Accent is louder by | 6.9 dB | 9.8 dB | 10.1 dB |
| Slide to 90 % | 58 ms | 58 ms | 36 ms |

The slide stays longer on purpose, the Devil Fish manual gives 60 ms.

## Alternatives considered

- **Use Open303 as the engine**: proven, but it has no Devil Fish mods and models accents in a row
  only weakly.
- **Record real machines**: the best reference. None were available, so this is still open.

## Consequences

- Old sessions load, but sound different because some knob curves changed.
- Open303 is a model itself. How close this is to a real machine is not proven, and decay times,
  the mix of the cymbal and the tuning of the toms are partly chosen by hand.
- Third party notices are in `THIRD_PARTY.md`.
