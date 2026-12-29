# 5. Analog front panel

Status: Accepted
Date: 2026-12-29

## Context

Bordered boxes ([4](0004-lazygit-boxes.md)) were rejected in favour of an analog look.

## Decision

The interface is drawn as a front panel: knobs with pointers, slide switches, a piano keyboard,
LEDs, a display, and strips with folds between them. Values are printed in the middle of the
knobs, because a pointer alone cannot be read exactly in a terminal.

## Alternatives considered

- **Lists with bars**: easier to draw and to fit, but not what makes the hardware attractive. They
  come back in the compact view, see [14](0014-fullscreen-and-compact-view.md).

## Consequences

- Needs true colour and a lot of space: 112x34 characters for one machine.
- Needs drawing below the size of a character, see [7](0007-sextants-and-braille.md).
- Pointers stay red in every theme. Averaging colours had turned them grey.
