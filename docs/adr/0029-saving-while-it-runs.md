# 29. Save while it runs, never replace what others wrote

Status: Accepted
Date: 2026-12-30

## Context

The session was only written after `q`. Closing the window, ending a tmux session or `kill` threw
all changes away. A folder without write permission was noticed after quitting, when the work was
already gone. Two instances with the same session overwrote each other.

## Decision

- The session is saved two seconds after the last change, and every ten seconds while changes go on.
  A thread writes the file, so a slow disk does not hold up the screen. Nothing is written if nothing
  changed. A track that moves on to its next pattern is not a change.
- `Ctrl+S` saves at once and says so. Raw mode turns off the flow control that used to own this key.
- SIGTERM, SIGHUP and SIGINT end the program like `q`. They set a flag that is checked in each frame.
  The session is saved before the terminal is restored, because the terminal may be gone.
- Events are read in a thread of their own. crossterm 0.29 reads forever when its terminal is closed,
  so the main thread would never see the flag.
- Before writing, the file is compared with what was read or written last. If somebody else changed
  it, saving stops and a warning stays on the screen. `Ctrl+S` then replaces the file and keeps the
  other version next to it.
- The start checks if the file can be written and warns. If saving fails on `q`, the program stays
  open. A second `q` or a signal puts the session into a new file, `session.unsaved-TIME.toml`, next to
  the old one, in the config folder, in the home folder or in the temporary folder, and prints where.
- Links are followed, so a session kept among other dotfiles stays there.

## Alternatives considered

- **Saving inside of the signal handler**: hardly anything is allowed there, and it does not help
  against a crash.
- **A lock file for a second instance**: also stops harmless cases, and stays behind after a crash.
- **Comparing the time of the last change**: too coarse on some file systems, and touching a file is
  not changing it. The file is small enough to read.
- **Asking before a changed file is replaced**: one more state for the keys. A copy is safer than a
  question.

## Consequences

- There is no way to quit without saving. Undo is the way back.
- After `kill -9`, a crash or a power cut the last seconds are missing.
- Between the comparison and the replacement is a short moment in which a change by somebody else
  would be lost.
- signal-hook is a direct dependency now. crossterm already brought it along.
