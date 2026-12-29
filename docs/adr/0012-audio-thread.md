# 12. Sequencer in the audio callback, ring buffers to the interface

Status: Accepted
Date: 2026-12-29

## Context

A late audio callback is audible, a late frame is not. Steps have to start on the sample, whatever
the interface is doing.

## Decision

- Sequencer and engine run in the audio callback, which neither allocates nor locks.
- The interface sends messages through a ring buffer. The song is plain data and is copied whole
  when it changes.
- Samples for the display come back through a second ring buffer, the position through atomics. If
  the display is behind, samples are dropped.

## Alternatives considered

- **Sequencer in the interface with look-ahead**: what the browser draft does. Timing then depends
  on a timer, and edits arrive late.
- **Shared state behind a mutex**: simple, but the callback could wait for the interface.
- **One message per kind of change**: smaller messages, more ways to drift apart.

## Consequences

- Tests check that steps stay within one sample of the ideal time over 15 seconds.
- Copying the song costs about three kilobytes per change, sent at most once per frame or key.
- The message type is large on purpose. Boxing it would free memory in the callback.
