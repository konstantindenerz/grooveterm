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
- Names and grey text have a contrast of at least 4.5 to 1 in every case and look, lamps 3 to 1. A test
  checks it.
- With `NO_COLOR` the cursor and the switches are shown inverted.

**Names and places**

- The knob SLIDE is GLIDE, MUFFLER is DIRT, section 5 of the bassline is SHAPE. The sign that accents every
  note is ACC ALL and stands with RUN/STOP. Sessions keep the old keys, so they still load.
- GLIDE and FILTER FM stay where the hardware has them and get a second sign for section 2.
- The number 7 of the bassline stands at the steps. LAST and TRIPLET stand behind the patterns.
- DISTORTION moves next to its knobs. In that section left and right walk over the switch as well.
- The pattern numbers below the keys are gone. In write mode the letters of the keys are there.

**Keys and mouse**

- Keys with Option or Alt do nothing. Before, Option with `q` quit.
- `Ctrl+Z` and `Ctrl+Y` undo and redo everywhere, also while the letters play.
- The keys in the key bar and in the help can be clicked. The wheel also turns switches, the patterns of the
  track and the length.
- A click on the name of a drum picks it, a click on its lamp mutes it.

## Alternatives considered

- **SLIDE TIME**: the name on the hardware, but too wide for its place.
- **Clicks that change the step that plays**: nobody can aim at a step that is gone after 100 ms.
- **MODE next to the track**: easier to find, but the hardware has it with the switches, and Enter in the
  track does the same.
- **Lower level for DIRT 3**: it is louder than the others, but the tutorial track is mixed with it.

## Consequences

- Players of the TD-3-MO find SLIDE TIME under GLIDE and MUFFLER under DIRT. Older decisions use the old names.
- Pictures and videos from before show the old panel.
