# 33. The panel shows what it changes, and names say what they do

Status: Accepted
Date: 2026-12-30

## Context

A check of all 93 features found that the sound does what it says, but the panel does not always. While a
pattern ran, the keys and the block next to them showed the step that played, and a click changed the one
under the cursor. Lamps differed only in colour, and on bright cases the lit one was harder to see. ACCENT
and SLIDE each stood for several things, MUFFLER 3 made the sound brighter, and some controls stood next to
the wrong number.

## Decision

**What is shown**

- The buttons of the keyboard and the time block show the step under the cursor, and the block says which
  one that is. The lamps above the keys follow what sounds. The lamps of the drum steps are the running light.
- A lamp is a ring while it is off and filled while it is on. On bright cases it uses the accent colour.
- Names and grey text on the panel have a contrast of at least 4.5 to 1 in every case and look, lit lamps
  3 to 1. A test checks it. On the block with RUN/STOP a lit lamp has less, but its shape changes too.
- With `NO_COLOR` the cursor and the switches are shown inverted.

**Names and places**

- The bassline follows the TD-3-MO. The knob SLIDE is SLIDE TIME. MUFFLER and the ACCENT that accents every
  note stand right of VOLUME, and sessions still load.
- SLIDE TIME, SWEEP SPD, ACC SWEEP and FILTER FM are one field on the hardware, so they are section 5, MODS II.
  Before, section 2 was in two places with SWEEP in between.
- The 7 of the bassline is now next to the steps. LAST and TRIPLET come after the patterns.
- DISTORTION moves next to its knobs.
- The numbers below the keys pick a pattern, as on the hardware. In write mode the letters of the keys are
  there instead.

**Keys and mouse**

- Left and right walk from control to control, up and down turn or set it, for knobs and switches alike. The
  walk goes on to the next section in the same row. Before, the switches in SELECT had it the other way round.
- ACCENT is a switch of section 6 and shows its key, `A`. Like the mutes it is part of playing, so undo leaves
  it alone. On the hardware it works while it is held, but not every terminal reports when a key is let go.
- In the terminal, keys with Option or Alt do nothing. Before, Option with `q` quit.
- `Ctrl+Z` and `Ctrl+Y` undo and redo everywhere, also while the letters play.
- Single keys in the key bar and in the help can be clicked, ranges like `1-9` can not. The wheel also turns switches, the patterns of the
  track and the length.
- A click on the name of a drum picks it, a click on its lamp mutes it.

## Alternatives considered

- **GLIDE, DIRT and ACC ALL**: they say more about the sound, and MUFFLER 3 is brighter, not duller. But who
  knows the hardware looks for its names. The status line explains the rest.
- **Clicks that change the step that plays**: nobody can aim at a step that is gone after 100 ms.
- **MODE next to the track**: easier to find, but the hardware has it with the switches, and Enter in the
  track does the same.
- **Lower level for MUFFLER 3**: it is louder than the others, but the tutorial track is mixed with it.

- **A second and third label for section 2**: nothing changes its key, but it looks like three sections.
- **All nine mods in section 2**: one name less, but a long way with the arrows and no section 5.

## Consequences

- MUFFLER moves from section 5 to 6. DRIVE and WAVEFORM still differ from OVERDRIVE and WAVE.
- Pictures and videos from before show the old panel.
