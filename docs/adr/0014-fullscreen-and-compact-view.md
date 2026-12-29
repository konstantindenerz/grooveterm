# 14. Fill the terminal, compact view below 112x34

Status: Accepted
Date: 2026-12-29

## Context

The first version draws a fixed 136x34 panel in the middle of the terminal and leaves the rest
black. It should use the whole screen. Below 112x34 it only shows a message.

## Decision

- Blocks have a base size and a share of the space left over. Knobs, keys and displays scale with
  the area they get.
- Below 112x34 a compact view from 80x24 on replaces knobs with one line per control: name, bar,
  value.

## Alternatives considered

- **A larger font**: has the same effect without code, but is up to the user and does not use the
  space of a wide window.
- **Fixed layouts for a few sizes**: predictable, but every size in between wastes space.

## Consequences

- Positions no longer belong to the description of the controls.
- Emblems only scale in whole steps, since anything else blurs them.
