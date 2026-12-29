# 21. Keys for playing live that work whatever is in front

Status: Accepted
Date: 2026-12-29

## Context

A review from the view of an acid musician found three things that take too long while a pattern
runs. Muting a drum meant bringing the drums to the front and walking to the voice. Only one knob
could be turned at a time, although cutoff and resonance are usually played together. The machine
in the background could only change its pattern after a switch to it.

## Decision

- `F1` to `F8` mute the eight drum voices. `,` followed by a letter of the drum pads does the same
  where the F keys belong to the system.
- One control can be pinned with `P` or the right mouse button. `[` and `]` turn it, `{` and `}` by
  ten. `ö` and `ä` do the same, because brackets need a modifier on German keyboards. Resonance is
  pinned at the start. The choice is saved in the session.
- `<` and `>` queue the previous or next pattern of the machine in the background. Repeated presses
  count on from the queued one, and going back to the current one cancels the change.
- These keys have a table of their own that also applies while the letter keys play notes.
- The pinned control and its value are always in the key bar. Without room for the background view,
  the other machine gets one line with its pattern, the queued pattern and the drum voices.

## Alternatives considered

- **Digits with Shift for the mutes**: they give different characters on every keyboard layout.
- **A mute mode that stays on**: saves a key when several voices change, but takes the arrows away
  from the knobs until it is left.
- **Fixed keys for cutoff and resonance**: nothing to set up, but no help on the drums or for the
  other mods.

## Consequences

- Mutes are not quantised, they act at once.
- With two hands on two knobs, all their turns count as one or two changes for undo.
- Sessions without a pinned control start with resonance.
- A machine in track mode ignores `<` and `>` while it runs, and says so.
