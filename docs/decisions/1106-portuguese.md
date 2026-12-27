---
issue: 1106
summary: "Portuguese completes both Machinability catalogs in Brazilian Portuguese under the tag pt, which serves pt-BR and, until it has its own, pt-PT; a setup is preparação, a chip cavaco, a vise morsa, a fillet concordância, the taps are named by their lead; one word per thing in words/pt.json, and the page offers Português (Brasil)"
---

<!-- provenance: decision record for the Portuguese catalogs (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Portuguese, after Hungarian

The format, the checks and the review of a catalog are decided in [1106-machinability-languages.md](1106-machinability-languages.md).
This file records what the Portuguese PR adds.

**Decided.**

- *Brazilian Portuguese under the tag `pt`*, the tag that Make Parametric has. `findings::catalog` gives `pt-BR`, `pt` and
  `pt-PT` this catalog. A reader in Portugal so gets Brazilian words and not English. When a `pt-pt` catalog comes, it is
  found first for that tag, and nothing here changes.
- *Two forms.* one for 1 and other for every other number, 0 and 21 too, as in English, so `findings::plural` does not
  change. CLDR counts 0 as one in this language, but `0 locais` is right as well, and the check would need a new rule.
- *The words of Brazil where the glossary has the European one*: a chip is "cavaco" and not "apara", a weld "solda", a
  shank "haste", a mesh "malha", a vise "morsa". The glossary's "torno para máquinas" for the vise names a lathe in a
  Brazilian shop.
- *A setup is "preparação"* and never "configuração", which is a setting. The holding of a part is "fixação".
- *A fillet in an inside corner is "concordância"* and a round on an outside edge "arredondamento"; an edge is "aresta"
  and a corner "canto".
- *Taps.* The taper, plug and bottoming tap are named by their lead (de entrada longa, média, curta), as in Czech, Polish,
  Italian and Hungarian.
- *No article before a filled value*, nor a preposition joined with one ("do", "na"), because its gender is not known: the
  text puts a noun, a plain preposition or a colon there. A side is an adjective of "lado". `tests/text_pt.rs` holds both.
- *Style.* The reader is addressed with "você" and its imperative. Latin units and a decimal point, as in the other
  catalogs. A name the user types stays English, and so do the names of the drawn jaw bodies: a rating leaves out the
  bodies whose names start with `Fixture: `, also those that were drawn in another language.
- *Words* are in `scripts/plugin-text/words/pt.json`: the word of `data/glossary/pt*.tsv` where it has one in this sense
  and for Brazil, else an agent's choice, marked `(agent)`.
- *The reads of item 4 ran inside this PR.* Five agents translated. Four that did not translate read every text beside
  the English and corrected 43; two more read the texts that warn, limit or tell what to do a second time and corrected
  10. None of them found a reversed warning. The PR's author, who translated only the labels, then read a sample of the sentences that
  the stored parts give in Portuguese, with their values filled in, and compared which texts the other catalogs leave in English; 9 texts changed. The catalogs say "not natively
  reviewed" until a native speaker reads them.

**Why.** Portuguese is the next language in the order of the issue after Hungarian, but for Arabic: that one first needs a
page that runs from right to left.

**Dropped.** The tag `pt-BR` for the folder: a reader with `pt` or `pt-PT` would get English. A decimal comma: a user
copies the numbers into the fields and into G-code.

**Cost to change.** A native speaker's correction edits the text and adds its id to `_reviewed`, and the tool never
replaces such a text.
