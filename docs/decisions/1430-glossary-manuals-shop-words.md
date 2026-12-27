---
issue: 1430
summary: "Glossary: the export reads fr-manuals.tsv and a test fails on any unread file with native terms; index, spline and rotary say which of their two senses they mean; circular milling (569) and es fresa lead somewhere"
---

<!-- provenance: decision record for the glossary issue CamCraftLabs#1430; our own text. -->
## CamCraftLabs#1430 - The export reads the manual files, and the mixed senses and shop words are said

**Decided.** Four things, for one issue:

1. `scripts/glossary/termbase.py` reads `<lang>-manuals.tsv` as the file kind `manuals` and as a book row
   (`fr-manuals.tsv`, the French manuals of CamCraftLabs#1001, now reach `lookup` and `export`). A new test fails when
   any `.tsv` of `data/glossary` has a `native_term` column and no file kind reads it: the `LANG_FILE` kinds, or the
   agent files that `agent_rows` reads. The Wikidata test no longer demands that a labelled term have no book row:
   a manual row may fill it now, and the label must rank below every non-agent row and keep the same word.
2. The terms that mix two senses say so: `index` (41) means the operation, and the note of a row that names the device says so;
   `spline` (46) separates the CAD curve from the toothed shaft, and `rotary` (171) becomes the axis sense and points
   to `rotary table` (511), the second row that already exists; the rows that name a table keep their own sense in
   their meaning, so the page shows which sense each word came from. The meaning of the term file and the meaning
   column of every row of the three terms were changed together (75 files), so no row shows a stale source meaning.
3. The product term `circular milling` (569, Machinability) was added to `terms-products.tsv`: the rule texts of
   MACH-HOLE-BORE and MACH-HOLE-SIZE already say *circular milling* and *circular-mill*, and the issue names German
   *Zirkularfräsen* as a shop word that led nowhere. Every `<lang>-products-agent.tsv` gained the row, `agent` where
   the model gives the trade word with confidence (de *Zirkularfräsen*, es, fr, it, pt, ru, uk) and `agent-doubt`
   elsewhere. Each word is built on the language's own row for *milling* (235), and a test holds that; seven first words
   (zh-CN, ja, fi, nl, no, bg, hu) were not, and the review replaced them. The source tag names the model that gave the word, and the test that pinned the tag to `claude-*`
   now accepts any lower-case model tag.
4. Spanish *fresa* alone gained a row for `mill` (155) in `es-web.tsv`, read on the public page
   ES-INDUSTRIASRIOS-3 (section *Tipos de fresas usadas en el fresado*), `low`: one reader so far, the second reader
   and a native reader still to come; `es-web.md` counts the row and says so. The audit of the ten usual shop words
   of each larger language is in `docs/glossary-usual-words.md`.

**Why.** The export never read `fr-manuals.tsv` (CamCraftLabs#1001 left it open on purpose: folding it in needs a
file kind and a test), so 34 reviewed manual rows were invisible to `lookup` and to the glossary page. The same
silent gap could reopen with any new file: the folder test is the guard. *rotary*, *spline* and *index* each mix two
things (the issue's example: rotary table and rotary axis), and a translator reading one rank cannot tell which sense
a word came from. *Zirkularfräsen* and *fresa* are words a machinist types that the search answered nothing for;
the audit shows the same dead ends in the other larger languages, most of them needing a source or a native reader
that this PR cannot invent.

**Dropped.** New ranks for the second senses of *index* and *spline*: ranks are copied into every language file and
into the question cards, and a renumbering would touch them all (CamCraftLabs#1001 records the same cost for
fr-manuals.tsv); the meaning text carries the split instead, and *rotary table* (511) is the second row for *rotary*.
Reading `<lang>-manuals.tsv` into `camcraft_terms.py` (the catalog proposals): that is the i18n suggestion path of
CamCraftLabs#662, a different consumer with its own rules, left as it was. A stem-aware search for the plural and
hyphen dead ends of the audit: a change of the page search itself, recorded in the audit, not made here. Agent rows
for *circular milling* from a native reader: none exists; the `agent-doubt` mark says so until one does.

**Cost to change.** Another manuals file (say `de-manuals.tsv`) needs no code: the kind is generic, and the folder
test keeps it read. A further split of a term's senses needs the meaning texts and the row meanings kept together,
as here. A stricter Wikidata rule (a label never beside a book row) would have to drop the fr `subprogram` label
instead of ranking it below the manual row. The model tag of an agent row is free text; a repo that wants one
approved model per row must say so in the test again.
