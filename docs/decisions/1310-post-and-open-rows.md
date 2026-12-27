---
issue: 1310
summary: "ja post bare ポスト is a medium word and its reports drop 567 to 17; es start hole has its redo list; it post, es stepover, es spark gap, es mill-turn, ja setup sheet and it trunnion stay open with what is missing"
---

<!-- provenance: decision record for the glossary rows of CamCraftLabs#1310; our own text. -->

## CamCraftLabs#1310 - Japanese post: the bare ポスト is a medium word; the verb and the kept English go to the owner

**Decided.** `ja-web.tsv` gains a `medium` row for the bare ポスト (term *post*) from JA-GODO, section ポスト: the
vendor's own Japanese page for NAZCA5 CAM Mill uses the short form for the post module — the section heading ポスト,
ポスト作成 in the navigation, and the FAQ ポストは自分で編集できますか. The 550 ja post reports whose translation
carries ポスト go away; the guide check now reports 17 (docs/user-guide 0, site/content 17, 2026-12-26). The verb
sense and the wider meaning of the term stay with the owner: they are a change of `terms.tsv`, which this PR does
not make.

**Why.** By the rules of 1244-web-check.md one publisher gives `medium`: GODO is a Japanese company writing its own
Japanese page, not a translation, and it uses the word for exactly the module the term names. The two `high` rows
give the long form ポストプロセッサ; the low JA-ONSHAPE row is the same short word from a page that may be a
translation. The reports were not wrong words: the guide writes the short form of the same word.

The 17 reports that stay split three ways:

- 8 segments render the English verb "post" as 出力する without the word (ce46454f7de68578, 139d21daccf29ec8,
  f480f7354b838788, 2d5e49b5e9f435dd, e4a1bad4e51a8235, 20090a9c74a3cadb, 352772e35cf07f50, 4cf4b16640b3083a).
  The term's meaning (the post-processor) does not cover the verb; under a wider meaning the redo is ポストする,
  otherwise the owner marks these `other_sense` or changes the English.
- 7 segments keep the English feature and button name **Post** (699fb7eb702a5ddc, feee8ad707b8fd97, 1f714edf0da1517c,
  b7e723ba237c0b53, 0b1a08f68fdb16bf, caf1c7e4ee23008e, 2eb024012ef28356). If the app shows **Post** in English in
  the ja UI, the glossary may need a `keep-english` row for it; the owner decides with the UI.
- 2 are false positives: 37987df46495070e has *post-rest* boundaries (the wire rest, another sense) and
  b0741f5b2cf7f845 quotes an English control message ("the post is not held") that the translation keeps in English.

**Dropped.** `high`: one publisher. Marking all 567 reports `other_sense`: 550 translations carry the accepted
short form, so the row removes the reports without touching the guides. Asking a native reader on the short form:
the word is not doubtful — the vendor's own page uses it, and the two long-form rows already agree.

**Cost to change.** Removing the row returns the 550 reports; a wider meaning or a `keep-english` row for the app
name is one change each.

## CamCraftLabs#1310 - Spanish start hole: only the accepted word in the wire sense; 11 segments to redo

**Decided.** Only the accepted word is right for the wire-EDM sense. `es-web.tsv` gains a second `medium` row for
*taladro de inicio* from ES-INDUSTRIASRIOS-4, the wire-EDM page of the publisher the term already cites: section
"Cómo funciona la electroerosión por hilo" says "primero se hace un taladro de inicio por el que se enhebra el
hilo". 11 guide segments in operations-edm.md call the wire start hole *taladro previo* and are redone to
*taladro de inicio*:

e434cc162e8369c0, f388d69509c943af, 97de6ebe6fadbc4b, 8e42cc4ee766a78b, a9c97ff5db55e0bc, 30249dbd91c26d6d,
811ea8857296af72, f84a38ce5e6514a0, 0da0b63baa0f2457, c8571d5f3f48b291, 0c9bf4c792aa867d

The 12th report, 72c6a7f6068ca410 (order-of-operations.md), is not a redo: its English "start hole" is the pocket
cutter's pre-drilled hole ("drilling first gives the pocket cutter a start hole"), which the term's meaning (the
hole the wire is threaded through) does not cover; *taladro previo* is right for that sense. The owner may mark it
`other_sense` or change the English.

**Why.** The wire-EDM page uses the accepted word in exactly the sense of the term, from the same publisher as the
row that enforces it. No page found uses *taladro previo* for the wire sense: the only row for it, ES-GERLING-1984
p. 118 (low, es-books.tsv), is a pre-drilled hole for reaming.

**Dropped.** Accepting *taladro previo* as a second word for the term: no page shows the wire sense, and the two
other readings (reaming pre-drill, pocket-cutter pilot) are senses of their own.

**Cost to change.** The redo touches one page (operations-edm.md), 11 segments; the owner's `other_sense` on
72c6a7f6068ca410 removes the last report without a text change.

## CamCraftLabs#1310 - Italian post: the bare loanword stays a hint; the row stays open

**Decided.** No enforcement change; the row stays open. `it-web.tsv` gains a `low` hint for the bare loanword
*post* from IT-CALIBROPRO, section "Cosa fa concretamente un buon post processor": the page writes "Un post
sbagliato" and "Un post ben configurato", the loanword used bare as *il post*. The repo's own reader already marked
this source weak ("a private page or blog with no company, school or publisher behind it"), so by 1244-web-check.md
the row is `low` alone. The 415 it post reports stay: 402 translations carry the bare loanword (*post*, *postare*, *postarlo*), 12 render the English with an
Italian verb (*scrivere*, *generare*, *elaborare*, *postelaborare*) or another wording, and only 1 uses a full
form. What is missing: a publisher page (company, school or trade body) that uses bare *post* for the post-processor; the
Italian resellers read (DDX, Auton Sistemi, Easy Cam, CAM-PRO) all use the full forms. The verb sense goes to the
owner, as in ja.

**Why.** The only page found that uses the bare loanword is a private blog; a weak source is a hint alone, and the
resellers of the same machines write *post processor* and *post-processore*.

**Dropped.** Raising the row on the blog alone; redoing the 402 segments on that evidence: the guide's bare *post*
may be right, but the glossary cannot enforce a word from a weak page.

**Cost to change.** One publisher page settles the row either way; if the loanword is accepted, the 402 reports go
away without touching the guides.

## CamCraftLabs#1310 - Spanish stepover: the card asks the reader; the row stays open

**Decided.** No row changes; the card es-80 (questions/es.md) is updated to ask the right question: "Our word" is
now the enforced *paso lateral* (the cards README: "what the glossary has now"), the reported words move to "Other
word", and "Why we ask" names the Gerling near sense. The 29 reports stay: 26 have *anchura de fresado* (25
singular, 1 plural), 1 *separación entre pasadas* alone, 2 keep the English word. What is missing: the native
reader's answer on card es-80.

**Why.** No new page was found. ES-GERLING-1984 p. 154 uses *anchura de fresado* for the milling width (radial
engagement), a different parameter, so the guide's word is not shown wrong either; the enforced *paso lateral*
(ES-INTEREMPRESAS-18) names the stepover itself.

**Dropped.** Raising *anchura de fresado*: its only reading is the milling width, a near sense. Lowering *paso
lateral*: no page disputes it.

**Cost to change.** The reader's answer settles it: the row rises and the 26 reports go away, or the segments are
redone to *paso lateral*.

## CamCraftLabs#1310 - Spanish spark gap: no source for the guide phrases; the row stays open

**Decided.** No row changes; the row stays open. The 15 reports stay: 13 *distancia de chispa*, 2 *separación de
chispa*. No page found uses either full phrase for the EDM gap; the enforced word stays *gap* (high,
ES-INDUSTRIASRIOS and ES-INTEREMPRESAS-27). What is missing: a page written in Spanish that uses either full
phrase in the gap sense. The wire-EDM page ES-INDUSTRIASRIOS-4 says "Gap o separación: la distancia entre
electrodo y pieza" — the synonyms *gap* and *separación*, but not the phrases the guide writes.

**Why.** The guide's phrases are compositional (*distancia* + *chispa*), and no cited publisher carries them; the
rule of 1244-web-check.md needs a page that uses the word in the sense, not a model's judgement.

**Dropped.** A hint row for either phrase: no page shows it. Accepting the guide's phrases as they are: the owner
or the reader decides whether they are rows of their own, as the earlier decision file of this issue asked.

**Cost to change.** One page with either phrase settles it; otherwise the 15 segments redo to *gap*.

## CamCraftLabs#1310 - Spanish mill-turn: the hyphenated compound is a hint for the machine; the row stays open

**Decided.** No enforcement change; the row stays open. `es-web.tsv` gains a `low` hint for *fresado-torneado*
from ES-HEXAGON-2 (Hexagon's Spanish ESPRITCAM page, section Torneado): the page names "torno CNC, fresadora o
máquina de fresado-torneado" for the machine kind. The note says the machine sense, because es-web-rejected.tsv
records *fresado-torneado* from ES-HEIDENHAIN-TNC7-MACHINING-CYCLES PDF p. 59 for the process sense (mill-turning
as a software option); the two readings come from different pages, and the hint follows the machine one. The 23
reports stay: 15 hyphenated forms (*torneado-fresado*, *fresado-torneado*, *torno-fresadora*), 4 *centro de
torneado y fresado*, 1 *centro de torneado* alone, 3 keep *mill-turn*. The enforced word stays *máquina
multifunción* (medium). What is missing: a page written in Spanish by a Spanish publisher that uses the hyphenated
compound for the machine. The es cards are full (25), so the ask goes in the issue comment.

**Why.** The Hexagon page is the maker's own site and may be a translation of the English product text, so it is a
hint alone; the INTEREMPRESAS pages already give the machine-name words.

**Dropped.** Raising the compound: a maker page that may be a translation, and the rejected record shows the
compound also reads as the process.

**Cost to change.** One Spanish-written page settles it; the reader's answer then raises the row or the 15 segments
redo.

## CamCraftLabs#1310 - Japanese setup sheet: no source for 段取りシート; the ask goes to a reader

**Decided.** No row changes; the row stays open. The enforced word stays 加工指示書 (high, JA-GODO section 加工指示書機能：フォーマット and JA-JBM-3). The 11 reports stay: 8 段取りシート, 2 セットアップシート, 1 段取り表.
No page found among the ja sources the repo cites uses 段取りシート for the setup sheet — GODO and BIPROGY, both
vendor pages, write 加工指示書 for the sheet. The ja cards are full (25), so the ask goes in the issue comment, as
the earlier decision file of this issue did.

**Why.** 段取りシート is a word a model knows from the shop language, but no reachable page carries it in this
sense, and a hint is no source (1244-web-check.md).

**Dropped.** A `low` hint from model judgement: the rule refuses it. A card for term 149: the cards are full and
the more useful cards stay.

**Cost to change.** The reader's answer settles it: a row for 段取りシート (or the other words) and the 11 reports
go away, or the segments redo to 加工指示書.

## CamCraftLabs#1310 - Italian trunnion: no source for tavola basculante; the card waits

**Decided.** No row changes; the row stays open. The enforced word stays *tavola a culla* (medium,
IT-TECNORMACCHINESPA). The 13 reports stay: 6 have *basculante* (4 bare, 2 with *trunnion* kept), 3 have *culla*
(2 with *trunnion* kept), 4 keep *trunnion* alone. Card it-127 already asks between tavola a culla, tavola
rotobasculante and tavola basculante. The cited Mazak Italy page (IT-MAZAK, the low *tavola rotobasculante* row)
confirms the trunnion sense of *rotobasculante* ("La tavola rotobasculante è supportata alle due estremità"), but
no page found uses *tavola basculante* alone for the trunnion. What is missing: an Italian-written page that
settles *tavola a culla* against *tavola basculante*, or the reader's answer on card it-127.

**Why.** *basculante* alone means "tilting" and covers any tilting table; whether the shop narrows it to the
trunnion is the reader's question, and the card already asks it.

**Dropped.** Raising *tavola basculante*: no page uses the phrase for the trunnion sense.

**Cost to change.** The reader's answer settles it: a row for *tavola basculante* and the 6 reports go away, or
the segments redo to *tavola a culla*.

## Method

- Search engines were unreachable from this sandbox (DDG anomaly challenge, Bing poisoned results, Yandex captcha,
  SearX 429, Google JS-only). The pages were read directly from the sources the repo already cites
  (`data/glossary/*-web-sources.tsv`) and from known vendor sites; each new row names its page.
- Guide-check re-runs of 2026-12-26: `python3 -I tools/docs-i18n/docs_i18n.py check --repo ~/code/Camcraft --ref
  322142d5cf` (ja, es) or `--ref 97e7fdadf53e` (it), `--path docs/user-guide` and `--path site/content`, `--lang`,
  `--memory pilot/docs-full/memory`. ja post: 567 → 17. The es counts are unchanged (start hole 12, mill-turn 23,
  stepover 29, spark gap 15), because the guides still carry the reported words; the redo lists above are that
  work.
- Counts are over the stored memory of `pilot/docs-full` only; the earlier decision file of this issue dedups over
  both memory trees and can differ by a few segments (it post 415 here, 418 there).
- No Rust file changes; the glossary and docs-i18n suites run: 203 and 269 pass, and
  `python3 scripts/layout/decisions.py --check` is clean.
