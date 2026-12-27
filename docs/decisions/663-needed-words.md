---
issue: 663
summary: "Post checker: on LinuxCNC a G33 or G33.1 with no K (in each block of the thread) or no axis word, an M61 with no Q or a negative one, a G52 with no axis word and a G53 alone are errors; PathPilot has the M61 errors and a warning for G33 and G33.1; each other G53 with no axis word is a warning on both"
---

## CamCraftLabs#663 - Post checker: words that G33, G33.1, M61, G52 and G53 need

**Decided.** Two rule files, `linuxcnc-needed-words.json` and `tormach-pathpilot-needed-words.json`, with the rule kinds that are there already. One new form of `block-words`, `all_each_move`: the words are needed in the block of the code and in each later block that moves in its mode. Guide: [postcheck-needed-words.md](../tools/postcheck-needed-words.md).

**Why.** The facts were in `data/ncfacts` and no rule used them. A rigid tap with no lead passed.

**K in each block.** The page asks for K and does not speak of later blocks. LinuxCNC `rs274` refuses a later block of a G33 or a G33.1 with no K ("K word missing"), so the checker does too. A later block is one with a word of any of the nine axis letters: `A2` after `G33 A1 K1` needs its K as `Z-2` does. `rs274` confirms X, Y, Z, A, B and C (`faults-axes.ngc` in the harness). Its standalone program has no U, V or W axis and refuses the letter, so for those three the same rule stands without a run that confirms it.

**Any axis letter for G33 and G33.1.** The page names X, Y and Z. `rs274` takes `G33 A1 K1`, so one of the nine axis letters is enough, as for G92.

**G53 is an error or a warning.** Both pages ask for an axis word, and neither says that the control stops. `rs274` refuses a G53 with no axis word when its block has no G0 or G1, also when G0 is on, and takes `G0 G53`. On LinuxCNC the first is an error and the second a warning. On PathPilot both are warnings. For this, `axis-word-required` has an optional field `without`: codes that take a block out of the rule. For G52, `rs274` always stops, so it is an error on LinuxCNC.

**PathPilot, G33 and G33.1: warnings.** The only pages with the needed words are those of the lathe, and the binding is that of the mill. The mill page gives K as the lead of G33.1.

**Dropped.** A Z on each G33.1 on PathPilot: that is the lathe's rule, and a mill can tap along another axis. A K of 0 and a fraction in the Q of M61: no fact refuses them, and `rs274` takes both. Haas and FANUC: no such facts are bound.

**Cost to change.** A line in a rule file for each code. The new form and the field `without` are additions to the binding format; bindings that are there need no change.
