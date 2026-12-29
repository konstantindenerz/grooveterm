# 2. Own sound model first, Open303 as reference

Status: Accepted. The comparison with Open303 followed in [22](0022-sound-checked-against-references.md)
Date: 2026-12-29

## Context

There is open source around the 303, under different licences:

| Project | What it is | Licence |
|---|---|---|
| Open303 | synth engine in C++ | MIT |
| JC-303 | plugin based on Open303 | GPLv3, its `dfl_*` filter files AGPL |
| OS-303 | firmware for the CPU of the original hardware, makes no sound | MIT |
| td3-base | reimplemented TD-3 firmware | MPL-2.0 |
| behringer-td3-editor | pattern exchange over SysEx | MIT |

The sound of the TD-3 is analog, so its firmware does not help with the sound.

The first plan was to port Open303 before anything else. The browser draft meanwhile had a model
of its own that could be played and measured.

## Decision

- The first version uses the model from the draft, ported to Rust. That got the program on screen
  sooner.
- Open303 is the reference to compare with. If parts of it are ported, its licence notice stays.
- Nothing is copied from GPL or AGPL projects.
- The mods follow the public description of the Devil Fish by Robin Whittle and a review of the
  hardware. That is documentation, not code.
- The drum voices are written from scratch.

## Alternatives considered

- **Port Open303 first**: closer to a known result, but nothing to see until it is finished.
- **Build on JC-303**: would put the whole program under GPL and AGPL.

## Consequences

- How close the sound is to a TD-3 is open. It has been measured, not judged by ear against the
  hardware. Recordings with known knob positions would help.
- The Rust engine was checked against the draft. A level error of about 4 dB in the bassline was
  found that way and fixed. Afterwards the overall level of a rendered pattern matched, with at
  most 0.63 dB difference in any 50 ms window.
