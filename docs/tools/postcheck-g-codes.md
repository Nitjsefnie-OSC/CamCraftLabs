# Post checker: G codes that the control does not have

A post that was made for one control can write a code that another control does not know, for example
the Haas `G187` or the FANUC `G5.4` in a LinuxCNC program. `camcraft-postcheck` reports each one.
CamCraftLabs#663; the decision is in [663-unknown-g-codes.md](../decisions/663-unknown-g-codes.md).

| Control | What is reported | Severity | Source |
|---|---|---|---|
| LinuxCNC | each G code that LinuxCNC does not define | error | LinuxCNC Documentation 2.9.7, p. 929 |
| LinuxCNC | each G number above 99 (`G154`, `G187`) | error | the same page |
| PathPilot | G9, G12, G13, G52, G74, G87 | warning | Tormach Knowledge Base, PathPilot Post Processor Guidelines, p. 1 |
| PathPilot | G15, G16 (they are for the plasma table) | warning | the same document, p. 2 |
| PathPilot | G8 | warning | Tormach Knowledge Base, Programming - 1100MX, p. 4 |
| Haas NGC, FANUC 0i-F | not covered: no fact | | |

On PathPilot the pages say "not supported" and name no alarm. A code that the control passes over is a
pocket or a hole that is not cut, so read the warning.

## What it does not see

- **Your own codes.** A LinuxCNC machine can define new G codes with `REMAP` in its INI file. The program
  does not show that, so such a code is an error here.
- **G7, G76, G88, G95 and G96 on PathPilot.** Its pages do not agree about them on a mill.
- **Other codes on PathPilot.** Only the codes above have a page that excludes them.
- **M codes.** LinuxCNC takes M100 to M199 from files of the user, and no stored fact names an alarm for
  the others.
- A block with an expression, or inside an O-word branch or loop: it is listed as not checked.

## Compare with rs274

```sh
cd harness/postcheck-rs274/g-codes
sh ../run.sh . list.txt out/g-codes-1 linuxcnc -
```

These are our own programs: `faults.ngc` has one such code in each block, `clean.ngc` has none.
It needs Docker; the `postcheck_lane` job of CI runs it.
