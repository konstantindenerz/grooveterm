# 10. A number per visible block, arrows that follow the screen, jump letters

Status: Accepted
Date: 2026-12-29

## Context

The first navigation ([9](0009-navigation-first-version.md)) put controls from different places
under one number and moved sideways through things that are stacked.

## Decision

- Every block that looks like one has its own number, `1` to `9`.
- Arrows follow the picture. Knobs sit side by side: left and right walk, up and down turn.
  Switches are stacked: up and down walk, left and right set them. `hjkl` do the same.
- `f` shows a letter on every knob and switch and jumps to the one typed.
- Backspace resets a control, undo covers knobs as well as notes, and the status line explains what
  is selected.
- In write mode `y` and `z` play the same note, because they trade places on German keyboards.

## Alternatives considered

- **Press the number again to move on**: keeps one key per section, but the way is still blind.
- **Only jump letters**: reach everything, but two keys for the next knob are too many.

## Consequences

- Tests check that each knob and switch can be reached by letter and by walking.
- Knobs and switches use the arrow keys the other way round. The key bar shows which one applies.
- The key bar and the help should come from the same table as the keys. That is part of the rework.
