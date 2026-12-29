# 9. Six sections, left and right walk, up and down turn

Status: Superseded by [10](0010-navigation.md)
Date: 2026-12-29

## Context

Sections should be directly reachable by number, as in lazygit.

## Decision

`1` to `6` select a section. Inside of it `h` and `l` walk through the controls in a fixed order,
`j` and `k` change the value.

## Alternatives considered

None were worked out.

## Consequences

Every control could be reached, but in section 3 MASTER it did not look that way. Its switches were
stacked on the left while left and right walked through them, and the volume knob sat at the far
right behind controls of another section. The test pressed keys and checked the focus, not whether
the way through a section made sense.
