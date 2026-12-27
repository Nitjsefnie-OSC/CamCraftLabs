---
issue: 1106
summary: "Polish completes both Machinability catalogs with the forms one (1 alone), few (2 to 4, 22 to 24) and many (the rest); a face is powierzchnia and a wall ścianka; one word per thing in words/pl.json, and the page offers Polski"
---

<!-- provenance: decision record for the Polish catalogs (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Polish, the third language with count forms

The format, the checks and the review of a catalog are decided in [1106-machinability-languages.md](1106-machinability-languages.md);
the derived `x.few` and `x.many` texts in [1106-russian-forms.md](1106-russian-forms.md). This file records what the
Polish PR adds.

**Decided.**

- *Three forms.* `findings::plural` gives Polish one for 1 alone, few when `n % 10` is 2 to 4 and `n % 100` is not 12
  to 14, and many for every other whole number (0, 5, 12, 21, 25), after the public CLDR plural rules. The CLDR "other"
  of Polish is the form of a fraction; our counts are whole, so `x.other` holds the same text as `x.many`.
- *A face is "powierzchnia"*, though the glossary has "ściana" from the SolidCraft catalog: a wall is "ścianka", and one
  letter must not tell a face from a wall in a warning about thin walls.
- *A filled value comes in the nominative.* A side is an adjective of "strona" (górna, dolna, lewa) in quotes, and a text
  puts a noun or a colon before a value, never a bare preposition. `tests/text_pl.rs` holds this.
- *Taps.* The plug, bottoming and taper tap are named by their lead (ze średnim, krótkim, długim nakrojem), as in Czech.
- *Style.* The imperative singular in instructions, as Polish programs use it, noun phrases in labels; Latin units, a
  decimal point as in the other catalogs. A name the user types, a SolidCraft command and the names of the drawn jaw
  bodies stay English.
- *Words* are in `scripts/plugin-text/words/pl.json`: the word of `data/glossary/pl*.tsv` where it has one in this
  sense, else an agent's choice, marked `(agent)`.
- *The reads of item 4 ran inside this PR.* Six agents translated; four that did not translate read every text beside
  the English, and were told to read the texts that warn or limit a second time (one of them did both in one read).
  They corrected 16 texts, some of them misleading, and found no reversed warning. The PR's author then read most of
  the Polish and corrected 14 more. The catalogs say "not natively reviewed" until a native speaker reads them.

**Why.** Polish has the largest glossary of the languages that lacked a catalog after Czech.

**Dropped.** The Russian rule for 21 (`21 otwór` is wrong in Polish). A decimal comma: a user copies the numbers into
the fields and into G-code.

**Cost to change.** A native speaker's correction edits the text and adds its id to `_reviewed`, and the tool never
replaces such a text.
