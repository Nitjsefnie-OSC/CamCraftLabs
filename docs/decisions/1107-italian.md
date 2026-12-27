---
issue: 1107
summary: "Italian joins Moldability after Machinability got it: both catalogs with the forms one and other, the molding words in senses/it.json (a sand core is anima, a mold core maschio, a finding rilievo), and two reads beside the English held by tests/italian.rs"
---

<!-- provenance: decision record for the Italian Moldability catalogs (CamCraftLabs#1107); our own text. -->
## CamCraftLabs#1107 - Italian for Moldability

The form, the checks and the review of a catalog are decided in [1107-moldability-locales.md](1107-moldability-locales.md), and the two count forms and the shared words of Italian in [1106-italian.md](1106-italian.md). This file records what the Italian PR adds.

**Decided.**

- *The words.* `scripts/plugin-text/senses/it.json` is the authority of the molding words. It takes the words of `data/glossary/it*.tsv` where they fit, and those of the Machinability catalog for what both plugins say (pezzo, faccia, angolo, spigolo, rilievo, the severities, the button labels).
- *Core.* The core of an injection or silicone mold is maschio; the sand or loose core of a casting is anima, the foundry's word.
- *Cavity.* The cavity of a mold is cavità; a hollow of the part is incavo, so that a refusal of a hollow does not read as a refusal of each mold cavity.
- *Gate and ingate.* The gate of an injection mold is punto di iniezione; in a casting and a silicone mold it is attacco di colata.
- *Flow leader* is ispessimento guida del flusso. The glossary's nervatura di flusso would name a rib.
- *Until* is "finché non": "finché è" can be read as "as long as it is".
- *A dent* is avvallamento, because ammaccatura is the mark of a blow.
- *No article before a filled value*, and tu for the reader, as in Machinability.
- *The reads of item 4.* Five agents translated. Three that did not translate read 2404 of the 2407 texts beside the English, and a fourth read the 770 texts that warn or limit a second time. They corrected 45 texts. Four limits or facts could be read the other way round (three "until", and a hinge without a round that read as good); no safety text of the pouring advice was reversed. The PR's author then settled 25 texts for one word per thing, and corrected one that a reader had changed; these have had no other reader. The review of the PR found the three missing texts (English ids that end in `.many`, which look like count forms) and gave their Italian, and a filled sentence that broke ("in il semistampo"). All readers are models; no native speaker has read the catalogs, and they say so.

**Why.** Machinability had to have Italian first (CamCraftLabs#1106), because a mold report shows its texts too.

**Dropped.** A decimal comma, as in Machinability.

**Cost to change.** A native reviewer edits a text and marks it `"reviewed": "<date>"`, which `merge` never replaces. A changed term is the senses file, the catalogs and `tests/italian.rs`.
