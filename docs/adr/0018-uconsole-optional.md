# 18. The uConsole is an optional target

Status: Accepted, works on the device
Date: 2026-12-29

## Context

The program should also run on a uConsole, a handheld with Linux on ARM and a small screen. If that
does not work, it should rather be left out. The device was not reachable on the network when this
was planned.

## Decision

One short test at the end: does it build there, does it play without dropouts, is it readable on
the screen. If not, the target is dropped. No special cases in the code either way.

## Alternatives considered

- **Treat it as a full target from the start**: its limits would shape the layout for everyone.
- **Drop it right away**: ALSA is supported by `cpal`, so it may simply work.

## Consequences

- Nothing else waits for it.
- The compact view helps there, but is built for small terminals in general.

## Result

Tested on 2026-12-29 on a uConsole (64 bit ARM, 4 cores) with a program built on another computer,
in a terminal of 142x36 characters and with the volume at zero:

- PipeWire counted no dropouts during the test of a few seconds, with 512 samples per block.
- The running program takes 36 % of one core and 10 MB. The sound alone takes about 9 %.
- No code for this device was needed.

Afterwards it ran full screen on the built-in display with 142x36 characters and was found to work
well there. A longer run was not measured.
