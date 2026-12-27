# Post checker: the end of the program

A file that was cut off, for example by a broken transfer or a full disk, can look like a good program:
each block in it is correct. `camcraft-postcheck` now says when a program has no end. CamCraftLabs#663;
the decision is in [663-program-end.md](../decisions/663-program-end.md).

| Control | Reported | Severity | Source |
|---|---|---|---|
| LinuxCNC | no M2, M30 or M99, and not between two `%` lines | error | LinuxCNC Documentation 2.9.7, p. 908 |
| LinuxCNC | the first line is `%` and there is no second one | warning | the same page |
| FANUC 0i-F | no M02, M30 or M99: the control gives alarm SR5010 at the end of the file | error | D74F-0210-PB11/02.1, p. 111 |
| Haas NGC | the first line is `%` and there is no second one | warning | Haas Mill Programming Workbook (2015), p. 28 |
| Haas NGC, PathPilot | no M2, M30, M99 or M199 | warning | our own rule: no stored fact asks for an end code |

The finding is on the last block of the program: look there first, and post or send the file again.

A file with more than one program (`O1000` ... `O2000` ...) is checked program by program, so a
subprogram with no M99 is found too.

A part of a program that you paste into the [page](https://labs.craftydevs.org/postcheck-web/) has no end, so it
gets this finding as well. Add `M30` to it, or read past the finding.

## What it does not see

- A cut after the M30: a local subprogram (Haas M97) or an O-word subroutine that is not complete.
- A program that ends only in a branch (`IF [#1 EQ 1] THEN M30`), or with an M code from a parameter
  (`M#1`): the checker does not know whether it ends there, and says nothing.
- A file that holds only O-word subroutines, or whose last block is a `GOTO`: it needs no end code.
- A program number written as `:1000`, or a program with a name (`<PART>`): the programs of such a file
  are read as one.

A FANUC program whose last block closes a loop that never ends (`WHILE [1 EQ 1] DO1` ... `END1`) gets the
finding, although it does not reach the end of the file.

## Compare with rs274

```sh
cd harness/postcheck-rs274/program-end
sh ../run.sh . list.txt out/program-end-1 linuxcnc -
```

These are our own programs: each `cut-*` has no end, each `end-*` has one. It needs Docker; the
`postcheck_lane` job of CI runs it.

At the end of a program with no end, `rs274` prints its message again and again and never stops. The
runner `lane/nc-sim-rs274.sh` therefore keeps the first message only (`lane/rs274-end.awk`) and then
stops `rs274` (`lane/rs274-programs.sh`). A program that takes more than 300
seconds fails the run.
