---
issue: 1107
summary: "Czech joins Moldability after Machinability got it: both catalogs with the forms one, few and many, the molding words in senses/cs.json with the riser always a napájecí nálitek beside the boss, and two reads beside the English held by tests/czech.rs"
---

<!-- provenance: decision record for the Czech Moldability catalogs (CamCraftLabs#1107); our own text. -->
## CamCraftLabs#1107 - Czech for Moldability

The form, the checks and the review of a catalog are decided in [1107-moldability-locales.md](1107-moldability-locales.md), the derived `x.few` and `x.many` texts in [1107-russian.md](1107-russian.md), and the count forms and shared words of Czech in [1106-czech.md](1106-czech.md). This file records what the Czech PR adds.

**Decided.**

- *The words.* `scripts/plugin-text/senses/cs.json` is the authority of the molding words. It takes the words of `data/glossary/cs*.tsv` where they fit, and those of the Machinability catalog for what both plugins say (součást, plocha, díra, poloměr, nález, the severities, the button labels).
- *Boss and riser.* Czech calls both a nálitek. The riser is always a napájecí nálitek, and nálitek alone is the boss.
- *Where the senses differ from the glossary or from Machinability.* An undercut is podkos (the glossary's word; Machinability says podříznutí, for an undercut that a cutter must reach). The sprue is hlavní vtok, short for the glossary's hlavní vtokový kanál, and vtokový kůl in a casting. The ingate of a casting is zářez. A material of an injection mold is plast, and pryskyřice is a casting resin only.
- *A filled value comes in the nominative*, after a noun or a colon ("pro materiál {material}"), as in Machinability.
- *Three words for the shop-terms test* (`tests/shop_words/mod.rs`): ústí, hlavní vtok and vyhazov, because an inflection changes the first word of a two-word term.
- *The reads of item 4.* Agents that did not translate read all 2385 texts beside the English, and two more read the 752 texts that warn or limit a second time. They corrected about 100 texts and found no reversed warning or limit. `tests/czech.rs` holds the words and the meanings that they corrected. All readers are models; no native speaker has read the catalogs, and they say so.

**Why.** Machinability had to have Czech first (CamCraftLabs#1106), because a mold report shows its texts too. One word for one thing is what a reader can check in 2385 texts.

**Dropped.** Boss as výstupek (the glossary and Machinability say nálitek). One text for few and many (`2 nálezů` is wrong).

**Cost to change.** A native reviewer edits a text and marks it `"reviewed": "<date>"`, which `merge` never replaces. A changed term is the senses file, the catalogs and `tests/czech.rs`.
