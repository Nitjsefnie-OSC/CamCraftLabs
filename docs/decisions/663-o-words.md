---
issue: 663
summary: "Post checker: on LinuxCNC and PathPilot an O-word end, else, break, continue or return with no open block of its label is an error, and so is a second branch or loop with a used label; a block with no end, other reuse of a label and a definition below the M30 are warnings; a call above the definition is an error on LinuxCNC and a warning on PathPilot"
---

## CamCraftLabs#663 - Post checker: the structure of O-word subroutines, branches and loops

**Decided.** A new rule kind, `o-words`, in a new category "O-word subroutines, branches and loops". A rule names a fault and the keywords for which it is reported. Guide: [postcheck-o-words.md](../tools/postcheck-o-words.md).

**Why.** The checker listed each O-word line as "not evaluated" and said nothing about a missing `endif` or a label that is used twice. Both controls stop at a used label and at an end with no start, and the facts were in `data/ncfacts` with no rule that used them.

**Error where a page names an alarm.** LinuxCNC p. 995 and Tormach's pages say that the interpreter aborts. LinuxCNC has an INI bit that turns the alarm into a warning: a program that needs it depends on a setting of the machine, which is an error in this checker, as for the work offset (#5220).

**Warning where a page gives the form only.** A block with no end, a label that two subroutines use, a second `do` or `sub` with a used label, and on PathPilot a call above the definition. The pages say how it must be and name no alarm.

**A call above the definition is an error on LinuxCNC.** The page (p. 990) says that the definition must come first and names no alarm. `rs274`, run as an external program in the CI lane, refuses such a program: it comes to the definition after the call. This result is not used for PathPilot.

**A definition below the M2 or M30 is a warning on both controls.** The main program never comes to it, and `rs274` gives no error. The page still says that the definition comes first. Below the second `%` line it is an error on LinuxCNC: the file has ended there.

**An M2 or M30 ends the program also with an assignment in its line** (`M30 #1=1`): LinuxCNC p. 921 lets words and assignments mix. After an M word from an expression, or an M99 (LinuxCNC p. 991: in a main program it jumps to line 1), the end is not certain: the O-words below it are not read, and the report says from which line.

**The same label in one scope and in two.** The alarm fact says "already defined elsewhere" and does not say how far. Inside one subroutine, or inside the main program, it is an error. Between two subroutines it is a warning: `rs274` runs such a program.

**Nothing when it is not certain.** A label from an expression, or a line whose keyword cannot be read, switches the check off for the file, and the report lists that line as not checked. Below the end of the program such a line is only text and changes nothing. On PathPilot a `break` with the label of an `if` is not reported: one Tormach page allows it, another names an alarm.

**Dropped.** Six-digit labels on PathPilot, crossed blocks and a definition inside another one: no alarm fact for them. The calls of a subroutine that is in no file: it can be a file of its own on the control.

**Cost to change.** One module and one rule file for each of the two controls. The report has one more category: at fold-in, an addition.
