# 31. Names of their own for the machines

Status: Accepted
Date: 2026-12-30

## Context

The panel showed a big 303 and 606 where a machine carries its name, and the README called the program
"a 303 and a 606". TB-303 is a trademark of Roland in the EU and the US, also for music software.
Naming a device to compare with it is one thing, calling the own one by its number is another.

## Decision

- The machines are called Bass 3 and Drum 6. The panel shows only the number, large, next to a wave or
  four beats. The text always says Bass 3 and Drum 6, because `3` and `6` alone are keys.
- The tagline is "Acid bassline and drum machine for your terminal."
- TB-303 and TR-606 stay where they mean the hardware: measurements, records, credits, search topics.
  README and page say that the project has no connection to Roland.
- The value `303` for the emblem in themes and sessions is still read and means `number`.

## Alternatives considered

- **B4SS and B34T**: in large letters the name took two lines, and an SS of its own is out of the question
  in Germany.
- **TD-3 and RD-6**: these are products of Behringer.
- **BA55 and BEA7**: valid hex numbers, but the last digits are harder to read as letters.
- **0xB and 0xD**: short, but nobody understands them without an explanation.
- **303 and 606 in hex or octal**: the same numbers in disguise.
- **Remove every mention**: the measurements would lose what they were measured against.

## Consequences

- Who searches for a 303 finds the project through the text, not through the panel.
- "Groovebox" stays out of the tagline as well, "groove box" is a trademark of Roland in the EU.
