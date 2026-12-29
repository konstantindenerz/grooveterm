# 24. MIT licence, releases built by GitHub

Status: Accepted
Date: 2026-12-29

## Context

The program is to be public and easy to install without knowing Rust. It runs on macOS and Linux.

## Decision

- The licence is MIT, like Open303 and Phosphor, which parts of the sound are based on.
- The first release is an alpha. MIDI has not met real devices, the sound has not been compared with
  real machines, and keys and session file may still change. It becomes a beta once that is done.
- A tag builds programs for macOS and Linux, each for Intel and ARM, and puts them on a release. The
  Linux ones are built on an old Ubuntu, because a program needs at least the glibc it was built with.
- With Rust, `cargo install --git` works too.

## Alternatives considered

- **crates.io now**: needs all three crates there, and the name `rack` is taken. Later.
- **Homebrew and AUR now**: each needs its own recipe with every release. Later.
- **Programs built on a developer's computer**: nobody could check what is in them.

## Consequences

- The programs are not signed by Apple. macOS blocks a download from the browser at first.
- There is nothing for Windows, where nobody has tried it.
