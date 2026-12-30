# 19. Length and scale per pattern, knob positions per step

Status: Accepted
Date: 2026-12-29

## Context

Every pattern had sixteen sixteenths, and both machines shared one step counter. Acid lines often
run over odd lengths against a straight beat, and the 303 and 606 both have a triplet scale. The
review of the first version also missed moving more than one knob over a pattern.

## Decision

**Length and scale**

- Each pattern of each machine has a last step from 1 to 16 and a scale: four steps to the beat, or
  three. Steps behind the last one are kept and shown faded.
- A machine ends its own pattern, and that is when its chain moves on or its queued pattern starts.
  No common bar pulls the machines back together by itself. Stop and run does that, or `R` with a
  realign at the next bar, see [27](0027-what-follows-a-step.md).
- One clock counts beats, and each machine compares the position of its next step with it. Machines
  of different scale therefore stay together through changes of tempo.
- Shuffle delays every second sixteenth of the clock, not every second step of the pattern. With an
  odd length the groove stays where the other machine has it. Triplets are not shuffled.
- After a change of scale the next step goes back to the grid of the new one.

**Locks**

- A step of the bassline can hold a position for cutoff, reso, envelope, decay, accent, both filter
  decays and drive. It counts from the start of the step to the start of the next one, also on ties
  and rests.
- In write mode, turning one of these knobs writes to a step: the one that plays while running, the
  one under the cursor while stopped or while the view is held
  ([28](0028-view-apart-from-playback.md)). While running, a sweep goes on from where it was, over all
  steps it passes. Only steps that pass while the knob turns are written.
- The knobs on the panel show the position that counts, so locked steps move them.

The song remains plain data that is copied to the audio thread. A sweep is one undo step.

## Alternatives considered

- **Switch both machines at a common bar**: easier to follow, but cuts patterns off or needs a rule
  for what the shorter one does while it waits.
- **A step counter for each machine that counts samples**: drifts apart when the tempo changes in
  the middle of a step.
- **Locks for every knob**: tempo, volume and the switches make little sense for a step, and eight
  values keep the song small.
- **A latch that keeps writing after the knob stops**: erases locks further on without a warning.

## Consequences

- The song has grown to a few kilobytes, which every change copies.
- Sessions list the lengths, the triplet patterns and one table for each step with locks. Files
  without them load as sixteen straight steps.
- A lock changes the knob at once. Clicks from large jumps depend on how the voice smooths them.
