# 26. Bassline fitted to recordings of an x0xb0x

Status: Accepted
Date: 2026-12-30

## Context

[Record 22](0022-sound-checked-against-references.md) compared the bassline with Open303, which is a
model itself. A second review found eleven loops of an x0xb0x, a rebuild of the TB-303, that play the
same line at 134 BPM with known positions of CUTOFF, RESO, ENV MOD, DECAY and ACCENT (Laban on
freesound.org, sounds 50480 to 50490, CC BY 3.0). Against them the bassline had too much bass and
too little between 150 and 400 Hz, and the same knob positions sounded far too bright.

The review also found that switching MUFFLER and locks on DRIVE clicked, that high DRIVE folded back
audibly, that the lower third of DRIVE was nearly silent, and that a slide onto a note that had
already ended made no sound.

## Decision

**Fit.** One set of values had to explain all eleven loops at once. Each loop was lined up with the
render by its first attacks. The distance is the mean difference in dB over 96 windows and 24 bands
from 55 Hz to 10 kHz, after taking out the overall level. For each high pass the curves were fitted again:

| High pass in the feedback | Distance |
|---|---|
| 150 Hz (from Open303) | 3.7 dB |
| 80 Hz | 3.2 dB |
| 50 Hz | 3.0 dB |
| 35 Hz | 2.95 dB |

- The high pass goes to 50 Hz. Below that the loops cannot tell the values apart, and a higher one
  keeps more of the bottom on low notes. The two coupling stages take the values of Open303, 44.5 and
  24.2 Hz instead of 30 and 15.
- CUTOFF, RESO and ENVELOPE follow the x0xb0x up to three quarters of the turn. Its full CUTOFF is
  at about 84 here and its full ENVELOPE at about 92. The rest is the wider range that the machine
  had before and that the start sound needs. With ACC SWEEP on 2, RESO ends where the plain machine
  does.
- The decay knobs and ACCENT stay. Half a turn of decay fits. Three quarters and full are two to
  three times as long as on the x0xb0x, which is the wider range of the Devil Fish.
- DRIVE falls to silence evenly below the middle. From the middle up it is unchanged.
- The start values moved with the curves: CUTOFF 80, RESO 96, ENVELOPE 92. The factory patterns hold
  no locks.

**Old sessions.** The file has a new number, `curves = 2`. If it is missing, CUTOFF, RESO, ENVELOPE
and DRIVE, also in locks, move to the positions that sound as before. Saving writes the number.

**Clean switching and high DRIVE.**

- A slide needs an open gate. Without one the note is struck.
- MUFFLER fades over. The level into the filter glides in dB, and what rings in the filter is
  scaled along. A struck note fades the rest of the last one within 2 ms.
- Four times oversampling. Above DRIVE 50 the saturation also uses its mean between two samples,
  because the edge of a loud saw is steeper than any of these rates can show.

## Figures

`cargo test -p rack --release measure_the_bass -- --ignored --nocapture` prints these. The conditions
are in the comments next to it.

| | before | after |
|---|---|---|
| Same positions as the x0xb0x, mean distance | 8.0 dB | 4.7 dB |
| the same with full CUTOFF at 84 and ENVELOPE at 92 | | 4.5 dB |
| Resonance above the bass, RESO 92, 500 Hz | 9.5 dB | 16.6 dB |
| the same at 200 Hz | 1.4 dB | 10.2 dB |
| the same at 100 Hz | 1.8 dB | 0.0 dB |
| the same at 2 kHz | 26.7 dB | 23.2 dB |
| Level at RESO 10 against 0 | -6.7 dB | -3.8 dB |
| Accent is louder by | 8.4 dB | 8.0 dB |
| Folding at DRIVE 50, 80, 99, C at 523 Hz | -72, -47, -46 dB | -95, -66, -64 dB |
| Load of the whole engine, one core of an M series Mac | 1.0 % | 1.4 %, 1.9 % at DRIVE 99 |

The distances and the load were taken with scripts outside of the repository.

## Alternatives considered

- **40 Hz, the first test value**: fits as well as 50 Hz, with less protection for low notes.
- **Stretch the curves over the whole turn, so that 99 is a full x0xb0x**: the best match with
  settings from guides, but CUTOFF would end at 840 Hz and the start sound could not be set.
- **An even curve through the lower half and the end**: easier to turn, but three quarters of CUTOFF
  would be an octave too bright.
- **Eight times oversampling**: twice the load for about 5 dB, judging by the step from two to four times. The
  mean gains 10 dB.

## Consequences

- One x0xb0x was measured, at three positions of each knob, from MP3 files. Another one may be
  trimmed differently. Open303 rests about two octaves higher at half a turn.
- CUTOFF moves slowly up to 75 and by about two semitones per position above.
- Old sessions keep their character but not every detail: there is more between 150 and 600 Hz, and
  accents follow the new position of RESO. A session written by hand needs `curves = 2`, otherwise its
  positions count as old ones.
- Still open: how loud RESO should be. The loops are all brought to the same peak and none has RESO
  below half, so they say nothing about the drop from 0 to 10. It is smaller now only because the
  curve starts slower. Recordings of a TD-3 exist, but not their settings.
