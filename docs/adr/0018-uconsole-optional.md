# 18. The uConsole is an optional target

Status: Accepted, not tested yet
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
