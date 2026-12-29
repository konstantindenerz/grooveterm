# 15. Workspace with a widget library, a core and two shells

Status: Accepted, web shell not built yet
Date: 2026-12-29

## Context

The interface parts should be reusable, and the preview in the browser should show what the program
really does. The first version is one crate in which panels, state, sound card and terminal know
each other.

## Decision

- **panelkit**: knobs, switches, buttons, displays, layout, themes and mouse areas as ratatui
  widgets. Depends on `ratatui-core` and knows nothing about music.
- **rack**: machines, sequencer, engine, state and panels. No terminal, no sound card, no clock and
  no files. The host passes in time and events and provides the sound output through a trait.
- **the program**: crossterm, cpal and files.
- **web**: the browser preview, see [16](0016-preview-runs-the-same-code.md).

Keys and mouse both produce commands, and one function applies them.

## Alternatives considered

- **Another widget framework**: none was found that draws hardware panels, and ratatui is already
  in use.
- **Modules in one crate**: less setup, but nothing stops a widget from reaching into the song.

## Consequences

- The crate boundary enforces the direction of dependencies.
- The core can be tested without a terminal or a sound card.
- More files and manifests than a program of this size strictly needs.
