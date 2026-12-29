# 1. Rust with ratatui and cpal

Status: Accepted
Date: 2026-12-29

## Context

The program is a terminal interface that makes its own sound. The audio callback has to deliver
samples on time while the interface redraws. Go was already installed on the development machine,
Rust was not.

## Decision

Rust, with `ratatui` for the terminal and `cpal` for sound output. `midir` is the candidate for
MIDI once that is built.

## Alternatives considered

- **Go**: available right away and good for terminal programs. Its garbage collector shares the
  process with the audio callback, which makes dropouts harder to rule out.
- **C++**: Open303 is written in it, so its code could be used directly. Rejected in favour of one
  toolchain with memory safety and an active terminal ecosystem.

## Consequences

- Rust had to be installed through `rustup`.
- Code from Open303 has to be ported, not linked.
- `cpal` covers CoreAudio and ALSA, so Linux stays possible.
