# Requirements

In the order they came up, all on 2026-12-29. "Draft" is the playable web page that came before the
program. The state is that of the start of the rework into a workspace.

| | Requirement | State | Records |
|---|---|---|---|
| R1 | A 303 or a similar machine that runs in the terminal | done in the app | [1](adr/0001-rust-ratatui-cpal.md) |
| R2 | Built like a Roland or the MSSIAH Bassline, sections directly reachable as in lazygit | done in the app | [4](adr/0004-lazygit-boxes.md), [5](adr/0005-analog-front-panel.md), [10](adr/0010-navigation.md) |
| R3 | Check what open source and firmware already offers and build on it where possible | done: sources and licences checked, own model, compared with Open303 | [2](adr/0002-sound-model-and-licences.md) |
| R4 | Plan first and a playable draft before the program | done in the draft | [16](adr/0016-preview-runs-the-same-code.md) |
| R5 | Code, docs, repository and commits in English | done in the app | |
| R6 | The code should read as if written by hand, not like generated boilerplate | ongoing | |
| R7 | Correction: no lazygit boxes, an analog mix of Roland, TD-3 and MSSIAH | done in the app | [5](adr/0005-analog-front-panel.md) |
| R8 | Braille versions to compare | done in the app | [7](adr/0007-sextants-and-braille.md) |
| R9 | Dark mode like the black TD-3-MO | done in the app | [6](adr/0006-td3-mo-controls-and-layout.md) |
| R10 | Closer to the TD-3-MO, with the features of the Devil Fish | done in the app | [6](adr/0006-td3-mo-controls-and-layout.md) |
| R11 | Correction: it does not chirp. It should chirp like a TD-3 | model replaced and measured, not confirmed by ear | [3](adr/0003-ladder-filter-and-envelopes.md) |
| R12 | Acid smiley instead of "303" on the yellow version | done in the app | [8](adr/0008-themes-as-data.md) |
| R13 | Correction: the smiley looks ugly | done in the app | [7](adr/0007-sextants-and-braille.md) |
| R14 | Keep all looks and themes | done in the app | [7](adr/0007-sextants-and-braille.md), [8](adr/0008-themes-as-data.md) |
| R15 | Correction: rethink the layout for people who love the TD-3-MO | done in the app | [6](adr/0006-td3-mo-controls-and-layout.md) |
| R16 | Smiley or 303 as a theme option | done in the app | [8](adr/0008-themes-as-data.md) |
| R17 | Correction: not every control in 3 MASTER can be reached sensibly | done in the app | [10](adr/0010-navigation.md) |
| R18 | Very good usability | done in the app, ongoing | [10](adr/0010-navigation.md) |
| R19 | A drum machine like the RD-6 in the same way | done in the app | [11](adr/0011-second-machine-606.md) |
| R20 | Both in one window: a key brings one to the front, the other shrinks to a small view at its side | done in the app | [11](adr/0011-second-machine-606.md) |
| R21 | Correction: more space around the smiley | done in the app | [7](adr/0007-sextants-and-braille.md) |
| R22 | See it live in the terminal | done in the app | [1](adr/0001-rust-ratatui-cpal.md), [12](adr/0012-audio-thread.md) |
| R23 | Critical review from the view of an acid musician who knows 303, 606, TD-3 and RD-6 | done, clear findings fixed, some wait for recordings of real machines | [3](adr/0003-ladder-filter-and-envelopes.md), [11](adr/0011-second-machine-606.md) |
| R24 | Find out whether something like this exists already | done | [17](adr/0017-existing-projects.md) |
| R25 | Switching themes should be easy | done, `T` opens a picker | [8](adr/0008-themes-as-data.md) |
| R26 | Use the full screen | done | [14](adr/0014-fullscreen-and-compact-view.md) |
| R27 | Use a UI framework or build one, so the parts can be reused. Clean structure, known patterns | done | [15](adr/0015-workspace-and-ports.md) |
| R28 | Plan and build the remaining steps: sound fixes, pattern length, MIDI, live controls | done, MIDI not tested with real devices | [2](adr/0002-sound-model-and-licences.md), [3](adr/0003-ladder-filter-and-envelopes.md), [19](adr/0019-pattern-length-triplets-and-locks.md), [20](adr/0020-midi.md), [21](adr/0021-live-controls.md) |
| R29 | Always see new features in the web preview | done | [16](adr/0016-preview-runs-the-same-code.md) |
| R30 | Suggestions for a name | done after several rounds: grooveterm | [23](adr/0023-name.md) |
| R31 | Run on a uConsole | done, runs on the built-in display | [18](adr/0018-uconsole-optional.md) |
| R32 | Leave the uConsole out if it does not work | rule for R31 | [18](adr/0018-uconsole-optional.md) |
| R33 | Describe all requirements and decisions in records | done with this file | [index](adr/README.md) |
| R34 | The sound has to be realistic, because people will criticise that first | checked against Open303 and published 606 values, not against real machines | [22](adr/0022-sound-checked-against-references.md) |
| R35 | A demo video for the README, no GIF | done, recorded by `docs/demo/record.mjs` | |
| R36 | A public repository, a first release and a way to install it | done as an alpha | [24](adr/0024-licence-and-releases.md) |
| R37 | No 303 and 606 as names of the own machines, names of their own instead | done, Bass 3 and Drum 6 | [31](adr/0031-names-of-their-own.md) |
| R38 | Fix what a second review found, without changing the picture, because films of the panel exist | done, only the help window changed | [34](adr/0034-second-review.md) |
| R39 | Pictures of the pages compared automatically, so a change of the picture is noticed | done, `tests/visual` with Playwright | [34](adr/0034-second-review.md) |
