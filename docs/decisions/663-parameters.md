---
issue: 663
summary: "Post checker: on LinuxCNC and PathPilot a local named parameter that is read with no value set above it is an error; a value for a read-only name is an error on LinuxCNC and a warning on PathPilot; on LinuxCNC a value for an INI entry, EXISTS with another argument than one name, and a parameter number outside 1 to 5602 are errors"
---

## CamCraftLabs#663 - Post checker: numbered and named parameters

**Decided.** A new rule kind, `parameters`, in a new category "parameters (#5, #<name>)". A rule names one of five faults. Guide: [postcheck-parameters.md](../tools/postcheck-parameters.md).

**Why.** The checker listed a line with a parameter as "not evaluated" and said nothing about a name that has no value. Both controls stop at such a line, and the facts were in `data/ncfacts` with no rule that used them.

**Local names only.** A global name (`#<_name>`) can have a value from an earlier program, the MDI line or a Python module of the machine, so a missing one is not certain. LinuxCNC p. 914 says that a local name of the main program also stays for the next run in one session. It is an error all the same: the first run after the control starts stops there.

**Nothing when it is not certain.** In a loop, a name that a line further down in the same loop sets is not reported: it can be for the next pass. A name that the program asks for with `EXISTS` is not reported. A subroutine that nothing in the file calls is not reported: LinuxCNC p. 572 says that a remapped code sets local names for its subroutine. With an `M98` in the file the names are not checked, and the report says so.

**This can pass a bad program** in the cases of the guide, under "What it does not see": the check follows the order of the lines and does not calculate which branch runs.

**Read-only names on PathPilot are a warning.** Tormach's macro page says that each of them is read-only and names no alarm; the alarm is on a page for the plasma machine only. Each name has its own rule with its own fact. On LinuxCNC p. 911 names the alarm, and a test checks that each name in the rule has a fact that calls it read-only.

**The last number.** LinuxCNC p. 912 gives 1 to 5602. Tormach's pages give 5399, 5428 and 10,320: no rule.

**Dropped.** Read-only numbers (`#5420`): no LinuxCNC fact says which numbers it refuses.

**Cost to change.** One module and one rule file for each of the two controls. The report has one more category: at fold-in, an addition. `KeptWords` moved from `binding.rs` to `cycle_words.rs` to keep the file under 400 lines; its public path is the same.
