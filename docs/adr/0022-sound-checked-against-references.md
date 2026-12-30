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
- Tune the drums to published values of the TR-606 parts. Recordings later showed that this is wrong
  for the snare and the high tom, see [25](0025-drums-fitted-to-recordings.md).
- Keep the properties that were found missing as tests.

Some of the results, in the order before, after, Open303:

| | before | after | Open303 |
|---|---|---|---|
| Resonance above the bass, RESO 92, 500 Hz | 33 dB | 10 dB | 8 dB |
| the same at 2 kHz | 36 dB | 34 dB | 21 dB |
| Accent is louder by | 6.9 dB | 9.8 dB | 10.1 dB |
| Slide to 90 % | 58 ms | 58 ms | 36 ms |

The slide stays longer on purpose, the Devil Fish manual gives 60 ms.

A second review from the same point of view measured the result again. These changes followed:

- Knob positions count from the first sample of a struck note. Before, a step after a CUTOFF lock
  started with a click. Slides and ties still glide.
- Above 3 kHz the feedback of the filter is reduced step by step. With CUTOFF wide open the whistle
  above 10 kHz is about 8 dB quieter, and the range from 1 to 5 kHz stays within 0.5 dB.
- Slides move the pitch instead of the frequency, so up and down take the same way.
- A bass drum or tom that is hit again fades its old tail in 2 ms instead of cutting it off.
- The sum is 2.5 dB quieter before it is rounded off. With the start values 0.14 % of the samples
  reach that range instead of 0.83 %.

Left open until there are recordings of real machines: the drop in level when RESO is turned up,
how much the plain position of ACC SWEEP may chirp, and the range of DRIVE and FILTER FM. The top
end of the snare was settled in 25.

## Alternatives considered

- **Use Open303 as the engine**: proven, but it has no Devil Fish mods and models accents in a row
  only weakly.
- **Record real machines**: the best reference. None were available, so this is still open.

## Consequences

- Old sessions load, but sound different because some knob curves changed.
- Open303 is a model itself. How close this is to a real machine is not proven. The drums have been
  compared with recordings since.
- Third party notices are in `THIRD_PARTY.md`.
