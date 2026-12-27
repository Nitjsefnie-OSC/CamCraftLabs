---
issue: 663
summary: "Post checker: a program with no M2, M30 or M99 is an error on LinuxCNC (unless it stands between two % lines) and on FANUC, and a warning on Haas and PathPilot; a first % line with no second one is a warning on LinuxCNC and Haas"
---

## CamCraftLabs#663 - Post checker: the end of the program

**Decided.** A new rule kind, `program-end`, in a new category "end of the program". It has two forms: `code` (each program of the file has one of these codes; with `percent_pair`, a file between two `%` lines needs none) and `closing_percent` (a file that starts with `%` has a second one). Guide: [postcheck-program-end.md](../tools/postcheck-program-end.md).

**Why.** A file that was cut off got a clean report on every control. The facts for LinuxCNC (p. 908), FANUC (D74F-0210-PB11/02.1, p. 111) and Haas (Programming Workbook 2015, p. 28) were in `data/ncfacts` and no rule used them.

**Error on LinuxCNC and FANUC.** LinuxCNC's page asks for M2, M30 or a pair of `%` lines. FANUC gives alarm SR5010 when it reads the end of the file, and M02 and M30 end a program without it. M99 counts as an end on both: it repeats a main program and ends a subprogram.

**Warning for a missing second `%`.** LinuxCNC's page calls it an error. But the control does not read past an M2 or M30, so a program with one runs to its end. A program with neither already has the error.

**Warning on Haas and PathPilot.** No stored fact says that they refuse a program with no end code. The finding is an own rule, as for a feed move with the spindle stopped: never an error, and it says that it has no control fact. The result of LinuxCNC is not used for PathPilot.

**Not reported when it is not certain.** An end code in a branch, an M word with an expression, a last block that jumps, and a file of O-word subroutines only. An M between brackets, in a name or inside a longer word (`DPRNT[DIAM#100[43]]`, `#<m30>`, `PRM[3201]`) is no M word, so it does not hide the finding.

**Dropped.** Blocks after the M30 or after the second `%`, which never run: subprograms stand there. An own-rule warning for a missing `%` where no fact asks for it.

**Tests of fragments.** Most older tests check a part of a program, which has no end. Their helper `tests/fragment` leaves out this finding; no assertion changed.

**The rs274 runner.** `rs274` repeats its message at the end of such a file for ever, so one cut-off program stopped the whole comparison. The runner now ends its output at the first message and stops `rs274` there; a program that takes more than 300 seconds fails the run.

**Cost to change.** One module, and one rule file for each of three controls. The report has one more category: at fold-in, an addition.
