# 13. The session is a readable TOML file

Status: Accepted
Date: 2026-12-29

## Context

Patterns, tracks, knobs and the theme should survive quitting. The file should be readable and
editable by hand.

## Decision

- One file, saved on quit and loaded on start. Another one can be given with `--session`.
- Patterns are text: `0^as` is semitone, octave, accent and slide, `-` rests, `~` ties. Drum rows
  are `x...x...`.
- Knobs are stored by name. Anything missing keeps its start value, values out of range are
  clamped.
- The file is written next to the old one and renamed, so a crash does not cost the session.
- A file that cannot be read stops the program instead of being replaced on quit.

## Alternatives considered

- **Binary or JSON dump of the state**: less code, but not pleasant to edit, and tied to the
  layout of the structs.

## Consequences

- The notation is an interface. New features such as pattern length have to keep old files
  readable.
- The note under a rest is not stored.
