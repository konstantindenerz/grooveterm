# 17. Continue although similar projects exist

Status: Accepted
Date: 2026-12-29

## Context

After the first version ran, a search looked for existing programs of this kind: GitHub, crates.io,
Hacker News, web search and two lists of terminal programs. Pages and partly source code were read,
nothing was run or listened to. GitLab, Codeberg, PyPI, npm and itch.io were not searched
specifically.

| Project | Close because | Different |
|---|---|---|
| [acidflow](https://github.com/1ay1/acidflow) | 303 and synthesised drums in one terminal window, MIT. By December 2026 also effects, ratchets, a CLAP plugin and Windows | no Devil Fish mods, no 606 kit, no triplets, no exchange with a TD-3 |
| [kazoo](https://github.com/tomWhiting/kazoo) | 303 and 808 in Rust | separate commands, AGPL |
| [ion](https://github.com/Arithrix/ion) | Open303 with drum kits | tracker, Linux only, GPL |
| [terminal-techno](https://github.com/matuskalis/terminal-techno) | drums, bass and an acid lead | plain grid, few sound controls |

Phosphor and SAMPire have a 606 kit, but no 303 was found in their descriptions.

## Decision

Continue. No project was found with the mods of the TD-3-MO, a drawn front panel, two machines with
a live background view and tapping in drums. The program is not presented as the first of its kind.

## Alternatives considered

- **Contribute to acidflow**: closest match, but a different interface idea and language.

## Consequences

- Ideas worth borrowing: parameter locks per step, help from the same table as the keys, a compact
  layout, and a 606 from component values.
- Code from the GPL and AGPL projects stays out, see [2](0002-sound-model-and-licences.md).
