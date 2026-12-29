# 16. The preview runs the same code as WebAssembly

Status: Accepted, not built yet
Date: 2026-12-29

## Context

The design was worked out on a playable web page written in JavaScript. It was then ported to Rust
by hand. New features should always be visible on that page. Keeping two implementations in step
would double the work, and the page would soon show something else than the program.

## Decision

Compile `rack` to WebAssembly and let the page draw its cell buffer and play its samples. The page
is updated after each step.

## Alternatives considered

- **Keep porting by hand**: no new parts, but two sound engines to compare.
- **Recorded sessions**: show the real program but cannot be played. This is the fallback if the
  page may not load WebAssembly.

## Consequences

- `rack` may not use anything missing in the browser, such as the system clock.
- The JavaScript draft is retired once this works.
