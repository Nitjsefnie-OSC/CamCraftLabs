---
issue: 1107
summary: "Hungarian joins Moldability after Machinability got it: both catalogs with the forms one and other, the molding words in senses/hu.json (a mold is szerszám, of silicone or sand forma), no suffix and no article at a filled value, and two reads beside the English held by tests/hungarian.rs"
---

<!-- provenance: decision record for the Hungarian Moldability catalogs (CamCraftLabs#1107); our own text. -->
## CamCraftLabs#1107 - Hungarian for Moldability

The form, the checks and the review of a catalog are decided in [1107-moldability-locales.md](1107-moldability-locales.md), and the count forms, the filled values and the shared words of Hungarian in [1106-hungarian.md](1106-hungarian.md). This file records what the Hungarian PR adds.

**Decided.**

- *The words.* `scripts/plugin-text/senses/hu.json` is the authority of the molding words. It takes the words of `data/glossary/hu*.tsv` where they fit, and those of the Machinability catalog for what both plugins say (alkatrész, lap, sarok, él, észrevétel, the severities, the button labels).
- *Mold.* The mold of a press is szerszám. A mold that is poured is forma (szilikonforma, homokforma), and a metal one kokilla.
- *Draft* is oldalferdeség, the word of the Machinability catalog. The glossary has the CAD command there (dőlés).
- *Gate and ingate.* The gate is gát; the ingate of a casting is rávágás. The sprue is beömlőcsatorna, and állócsatorna in a casting.
- *Pour rate* is öntési tömegáram. The glossary says térfogatáram, which is a volume, and the texts give lb/s.
- *Flow leader* is folyássegítő vastagítás. The glossary's folyássegítő borda would name a rib.
- *No suffix and no article at a filled value*, as in Machinability; `tests/hungarian.rs` checks both catalogs for it.
- *Two words for the shop-terms test* (`tests/shop_words/mod.rs`): oldalferdeség, and kidobó, because the glossary's ejector is the whole system.
- *The reads of item 4.* Five agents translated. Four that did not translate read all 2422 texts beside the English, and two more read the 778 texts that warn or limit a second time. They corrected 88 texts and found no reversed warning or limit. The PR's author then unified some words in all texts and corrected 11 more after reading the page's answers for the stored parts; these changes have had no other reader. All readers are models; no native speaker has read the catalogs, and they say so.

**Why.** Machinability had to have Hungarian first (CamCraftLabs#1106), because a mold report shows its texts too.

**Dropped.** A decimal comma, as in Machinability.

**Cost to change.** A native reviewer edits a text and marks it `"reviewed": "<date>"`, which `merge` never replaces. A changed term is the senses file, the catalogs and `tests/hungarian.rs`.
