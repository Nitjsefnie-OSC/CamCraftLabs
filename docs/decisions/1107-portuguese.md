---
issue: 1107
summary: "Brazilian Portuguese joins Moldability under the tag pt after Machinability got it: both catalogs with the forms one and other, the molding words in senses/pt.json (a gate is ponto de injeção, a riser massalote, an undercut contrassaída), no article at a filled value, and two reads beside the English held by tests/portuguese.rs"
---

<!-- provenance: decision record for the Portuguese Moldability catalogs (CamCraftLabs#1107); our own text. -->
## CamCraftLabs#1107 - Brazilian Portuguese for Moldability

The form, the checks and the review of a catalog are decided in [1107-moldability-locales.md](1107-moldability-locales.md), and the tag, the count forms, the filled values and the shared words of Portuguese in [1106-portuguese.md](1106-portuguese.md). This file records what the Portuguese PR adds.

**Decided.**

- *The words.* `scripts/plugin-text/senses/pt.json` is the authority of the molding words. It takes the words of `data/glossary/pt*.tsv` where they fit, and those of the Machinability catalog for what both plugins say (peça, face, canto, aresta, achado, the severities, the button labels).
- *Tag.* `pt` is Brazilian Portuguese and serves `pt-BR` and, until it has its own catalog, `pt-PT`, as in Machinability.
- *Undercut* is contrassaída, the word of the Machinability catalog. The glossary has contradesmolde, from the EU's termbase (IATE).
- *Gate* is ponto de injeção for each kind (lateral, em leque, em lingueta, capilar, em túnel). A silicone mold is poured, so its gate is entrada. The ingate of a casting is canal de ataque.
- *Sprue and runner.* The sprue is canal de injeção, and canal de descida in a casting; the runner is canal de distribuição.
- *Core* is núcleo, and macho for the core of a casting, as foundries say.
- *Sink mark* is marca de rechupe, because rechupe alone is also the hollow inside a casting (rechupe interno).
- *No article and no joined preposition before a filled value*, as in Machinability; `tests/portuguese.rs` checks both catalogs for it.
- *Two words for the shop-terms test* (`tests/shop_words/mod.rs`): face, because the glossary's word is the cut that flattens the top, and contrassaída.
- *The reads of item 4.* Four agents translated. Four that did not translate read all 2422 texts beside the English, and two more read the 778 texts that warn or limit a second time. They found no reversed warning; some limits were unclear or had lost their object, and `tests/portuguese.rs` holds the corrected ones. The PR's author did not take their "ponto de injeção" for a silicone mold. The author also changed a few texts after the sweeps of the words and after reading what the stored parts give in Portuguese with their values filled in; these changes have had no other reader. All readers are models; no native speaker has read the catalogs, and they say so.

**Why.** Machinability had to have Portuguese first (CamCraftLabs#1106), because a mold report shows its texts too.

**Dropped.** A decimal comma, as in Machinability.

**Cost to change.** A native reviewer edits a text and marks it `"reviewed": "<date>"`, which `merge` never replaces. A changed term is the senses file, the catalogs and `tests/portuguese.rs`.
