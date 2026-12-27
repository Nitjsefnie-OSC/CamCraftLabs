---
issue: 1106
summary: "Hungarian completes both Machinability catalogs with the forms one and other; no article and no suffix stands at a filled value; a setup is felfogás, a face lap, the Make it page munkalap, the taps are named by their lead; one word per thing in words/hu.json, and the page offers Magyar"
---

<!-- provenance: decision record for the Hungarian catalogs (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Hungarian, after Italian

The format, the checks and the review of a catalog are decided in [1106-machinability-languages.md](1106-machinability-languages.md).
This file records what the Hungarian PR adds.

**Decided.**

- *Two forms.* Hungarian has one and other, as English does, so `findings::plural` does not change. A noun after a number
  is singular (3 furat), so the two texts of a pair are often the same.
- *No article and no suffix at a filled value.* "a" or "az" and the vowel of a suffix depend on the sound of the word
  beside them, and the text does not know the value. A noun after the value carries the suffix ("M6 menethez"), or the
  value stands after a colon. For the same reason a "{k} times" is written as a ratio ("aránya több mint 4"), since
  -szer, -szor and -ször cannot be chosen. A fixed unit takes its suffix ("40 mm-es"). `tests/text_hu.rs` holds this.
- *A setup is "felfogás"*, never "beállítás", which is a setting. A face is "lap", an edge "él", a corner "sarok".
- *The Make it page is a "munkalap"*: "oldal" is also a side of the part, and "not on this page" read as "not on this
  side".
- *A through hole is "átmenő furat"*, so a clearance hole is "a csavar szabadfurata": the glossary has "átmenő furat"
  in both.
- *Taps.* The taper, plug and bottoming tap are named by their lead (hosszú, közepes, rövid bekezdésű), as in Czech,
  Polish and Italian.
- *Style.* The reader is addressed with "Ön", as in the Hungarian of Make Parametric. Latin units and a decimal point, as
  in the other catalogs. A name the user types and the names of the drawn jaw bodies stay English.
- *Words* are in `scripts/plugin-text/words/hu.json`: the word of `data/glossary/hu*.tsv` where it has one in this
  sense, else an agent's choice, marked `(agent)`.
- *The reads of item 4 ran inside this PR.* Five agents translated. Four that did not translate read every text beside
  the English and corrected 60; two more read the 685 texts that warn or limit a second time and corrected 10. None of
  them found a reversed warning. Some instructions could be read two ways ("húzza meg kézzel" is "pull it" and also
  "tighten it by hand"), and those are now plain. The PR's author, who translated only the labels, then read the
  sentences that the stored parts give in Hungarian. The catalogs say "not natively reviewed" until a native speaker
  reads them.

**Why.** Hungarian is the next language in the order of the issue after Italian, but for Arabic: that one first needs a
page that runs from right to left.

**Dropped.** "a(z)" before every value: correct, but hard to read in each sentence. A decimal comma: a user copies the
numbers into the fields and into G-code.

**Cost to change.** A native speaker's correction edits the text and adds its id to `_reviewed`, and the tool never
replaces such a text.
