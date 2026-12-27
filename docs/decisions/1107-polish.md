---
issue: 1107
summary: "Polish joins Moldability after Machinability got it: both catalogs with the forms one, few and many, the molding words in senses/pl.json (a boss is występ, a riser nadlew, a face powierzchnia), and two reads beside the English held by tests/polish.rs"
---

<!-- provenance: decision record for the Polish Moldability catalogs (CamCraftLabs#1107); our own text. -->
## CamCraftLabs#1107 - Polish for Moldability

The form, the checks and the review of a catalog are decided in [1107-moldability-locales.md](1107-moldability-locales.md), the derived `x.few` and `x.many` texts in [1107-russian.md](1107-russian.md), and the count forms and shared words of Polish in [1106-polish.md](1106-polish.md). This file records what the Polish PR adds.

**Decided.**

- *The words.* `scripts/plugin-text/senses/pl.json` is the authority of the molding words. It takes the words of `data/glossary/pl*.tsv` where they fit, and those of the Machinability catalog for what both plugins say (część, powierzchnia, ścianka, naroże, uwaga, the severities, the button labels).
- *Boss and riser.* The glossary has nadlew for both. A riser is nadlew, the foundry's word; a boss is występ, as in Machinability.
- *Rib and gusset.* A gusset is always żebro narożne; żebro alone is a rib.
- *Cavity.* The cavity of a mold is gniazdo; a hollow of the part is wnęka. With one word for both, a refusal of a hollow at the parting plane read as a refusal of every normal cavity.
- *A filled value comes in the nominative*, after a noun or a colon ("dla materiału {material}"), as in Machinability. A count without forms in the English becomes "liczba …: {n}".
- *Three words for the shop-terms test* (`tests/shop_words/mod.rs`): powierzchnia for a face, wypychacz for the pin where the glossary names the whole system, and the second stem of płaszczyzna.
- *The checks of the Czech PR moved to `tests/catalog_words/mod.rs`*, so that the test of each language is only its word lists.
- *The reads of item 4.* Three agents that did not translate read all 2445 texts beside the English, and a fourth read the 775 texts that warn or limit a second time. They corrected 43 texts and found no reversed warning or limit. `tests/polish.rs` holds the words and the main corrected meanings. All readers are models; no native speaker has read the catalogs, and they say so.

**Why.** Machinability had to have Polish first (CamCraftLabs#1106), because a mold report shows its texts too. One word for one thing is what a reader can check in 2445 texts.

**Dropped.** Boss as nadlew (it is the riser). Face as ściana (one letter from ścianka, a wall). A decimal comma, as in Machinability.

**Cost to change.** A native reviewer edits a text and marks it `"reviewed": "<date>"`, which `merge` never replaces. A changed term is the senses file, the catalogs and `tests/polish.rs`.
