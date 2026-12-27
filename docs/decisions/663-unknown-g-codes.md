---
issue: 663
summary: "Post checker: a G code that LinuxCNC does not define, or a G number above 99, is an error there; nine G codes that Tormach's pages exclude on a mill are warnings on PathPilot; Haas and FANUC are not covered"
---

## CamCraftLabs#663 - Post checker: G codes that the control does not have

**Decided.** A new rule kind, `g-codes`, in a new category "G codes that the control does not have". A rule names all the codes that the control has (`all_but`), some that it does not have (`these`), or the highest number (`above`). Guide: [postcheck-g-codes.md](../tools/postcheck-g-codes.md).

- **LinuxCNC: error.** Documentation 2.9.7, p. 929, gives an alarm for an undefined G code and for a number above 99. The list has the 88 codes that are the subject of a LinuxCNC fact.
- **PathPilot: warning.** G8, G9, G12, G13, G15, G16, G52, G74 and G87. The pages say "not supported" and name no alarm; another page says that a command that is not recognized may be passed over in silence.
- **Haas, FANUC: not covered.** No fact.

**Why.** `G187 P1` and `G5.4` passed on LinuxCNC with an empty report, and the control stops at them. The checker listed an unknown code only when its block had axis or arc words.

**The list is tied to the facts, both ways.** `verify` refuses a listed code that no fact names. A test refuses a G code that a fact names and the list does not have: without it, a new fact would leave a good program refused.

**G60.** The table of codes that a user cannot remap (p. 600) has G60, and no page says what it does. It counts as not defined. It is in the program for `rs274`, so the lane shows whether the interpreter agrees.

**Remapped codes.** An INI file can define more G codes. A program that needs one depends on a setting of the machine, which is an error in this checker, as for the work offset (#5220).

**Dropped.** The LinuxCNC list for PathPilot: a result of LinuxCNC is not used for PathPilot. G7, G76, G88, G95 and G96 on PathPilot: its pages contradict each other. M codes: no fact names an alarm for an undefined one.

**What it can miss.** An undefined code on Haas or FANUC, and one on PathPilot that no page excludes.

**Cost to change.** One rule file for each control and one module. The report has one more category: at fold-in, an addition.
