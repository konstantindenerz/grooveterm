# 13. The session is a readable TOML file

Status: Accepted
Date: 2026-12-29

## Context

Patterns, tracks, knobs and the theme should survive quitting. The file should be readable and
editable by hand.

## Decision

- One file, loaded on start and kept up to date while the program runs, see
  [29](0029-saving-while-it-runs.md). Another one can be given with `--session`.
- Patterns are text: `0^as` is semitone, octave, accent and slide, `-` rests, `~` ties. Drum rows
  are `x...x...`.
- Knobs are stored by name. Anything missing keeps its start value, values out of range are
  clamped.
- Mutes are stored as a list of names, because they change what is heard. An empty list is left out.
- A step or a drum name that cannot be read is an error with its line. It would otherwise turn into a
  C or a rest without a word, and the next save would make that permanent.
- The file is written next to the old one and renamed, so a crash does not cost the session.
- A file that cannot be read stops the program instead of being replaced.

## Alternatives considered

- **Binary or JSON dump of the state**: less code, but not pleasant to edit, and tied to the
  layout of the structs.

## Consequences

- The notation is an interface. New features such as pattern length have to keep old files
  readable.
- The note under a rest is not stored.
- Comments and the order of a file written by hand are lost with the first change.
- A session made before the steps were checked may be refused if somebody mistyped one by hand. Files
  written by the program always load.
