# 7. Sextants and braille, four looks

Status: Accepted
Date: 2026-12-29

## Context

A terminal cell holds one character and two colours. Round knobs need finer pixels. The first
version used shaded blocks, then braille alternatives were requested for comparison, and in the end
all of them were to be kept.

## Decision

Two techniques, four looks:

- **blocks**: sextants from Unicode 13, six pixels per cell. Every cell tries all splits into two
  colours and keeps the closest one.
- **line**, **halftone**, **night**: braille, eight dots per cell but only one colour. Outlines,
  dithered shading, and glowing scales on a black panel.

Emblems are exact bitmaps on the sextant grid in every look.

## Alternatives considered

- **Half blocks**: two pixels per cell, works everywhere, but too coarse for knobs. Kept as the
  fallback `--half-blocks`.
- **Image protocols** such as those of kitty: sharp, but tied to a few terminals and awkward inside
  tmux. Not pursued.

## Consequences

- Terminals and fonts without Unicode 13 glyphs show boxes in the blocks look and in the emblems.
- Smoothing small shapes did not work. The smiley was redrawn several times
  and ended up as a bitmap, smaller than before and with free space on both sides.
