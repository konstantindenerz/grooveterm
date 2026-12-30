# 8. Themes as data, emblem as an option

Status: Accepted
Date: 2026-12-29

## Context

There are four case colours (silver, yellow, C64, modded black) and four looks, which combine
freely. The yellow case should carry the acid smiley instead of "303", and that choice should be
configurable. Switching had to become easier than remembering a key for each option.

## Decision

- Look and colours are separate. A palette is a TOML file, light palettes derive their night
  version.
- The emblem, `number`, `smiley` or `evil`, is stored per palette. Yellow and modded start with the smiley,
  silver and C64 with the number.
- `T` opens a picker for case, look and emblem with live preview. Enter keeps the choice, Esc goes
  back.

Own palettes go to `~/.config/grooveterm/themes/`. One with the name of a built in palette replaces it.

## Alternatives considered

- **Palettes in code**: what the first version had. Every new theme would need a build.
- **One flat list of sixteen themes**: easy to page through, but hides that two things combine.

## Consequences

- A new theme needs no code.
- Palette files can be wrong. A broken one is skipped with a message and does not keep the program
  from starting. The session keeps the name of its case, so it is back once the file is repaired.
