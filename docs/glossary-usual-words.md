<!-- provenance: audit of the usual shop words per language against the glossary search (CamCraftLabs#1430); our own text, the words chosen by a model. -->
# The usual shop words: does the glossary search lead somewhere?

CamCraftLabs#1430 found words a machinist types into the [glossary page](glossary-page.md) search that lead nowhere:
German *Zirkularfräsen* (circular milling) and Spanish *fresa* alone (the milling cutter). This is the same look
over the ten most usual shop words of each larger language.

**Method.** The ten target languages with the most native speakers: de, es, fr, it, pt, ru, pl, tr, nl, ja. For each,
the ten words a shop is likeliest to type (tool, machine, operation and workholding words). The words were chosen by
the model (qwen4, 2026-12-26), not by a native reader; a native reader should correct the list. A word was checked
the way the page search checks it: lower case, without accents, as a substring of any native term of that language
(agent rows included). A word **leads somewhere** when at least one row of the language contains it; a **dead end**
is a word the search answers nothing for, or only with rows of another sense (then the note names them).

**What this PR changed.** *fresa* (es) now has its own row for the term *mill* (155):
[es-web.tsv](../data/glossary/es-web.tsv), read on the public page ES-INDUSTRIASRIOS-3, `low`, one reader so far,
the second reader and a native reader still to come. *Zirkularfräsen* (de) leads somewhere through the new product
term *circular milling* (569) and its agent rows: the Machinability rule texts already use *circular milling* and
*circular-mill* ([data/machinability/rules](../data/machinability/rules)), and the German rows of
[<lang>-products-agent.tsv](../data/glossary) give *Zirkularfräsen* (de), with an `agent` or `agent-doubt` mark
elsewhere. Everything below is the state after those two changes.

## de

| Word | Leads to | Note |
|---|---|---|
| Fräser | 21 rows, e.g. *Torusfräser* (bull nose, books) | |
| Bohrer | 14 rows, e.g. *Bohrernut* (flute, books) | |
| Werkstück | 10 rows, e.g. *Werkstücknullpunkt* (work offset, books) | |
| Aufspannung | 5 rows, e.g. *Aufspannung* (setup, books) | |
| Vorschub | 6 rows, e.g. *Vorschub* (feed, books) | |
| Spannzange | 3 rows, e.g. *Spannzange* (collet, books) | |
| Fräsmaschine | *Fräsmaschine* (mill, books) | |
| Drehmaschine | **dead end** | the term *lathe* (382) has no de row at all |
| Taster | 5 rows, e.g. *Messtaster* (probe, books) | |
| Kühlschmierstoff | *Kühlschmierstoff* (coolant, books) | |

## es

| Word | Leads to | Note |
|---|---|---|
| fresa | 38 rows, e.g. *fresa de punta esférica* (ball end mill, agent) | this PR adds *fresa* alone for *mill* (155) |
| fresadora | *fresadora* (mill, books) | |
| taladro | 6 rows, e.g. *taladro de inicio* (start hole, books) | |
| porta-herramientas | **dead end** | the row has *portaherramientas* (holder, books), one word; the hyphenated spelling finds nothing |
| fresado | 24 rows, e.g. *fresado* (milling, books) | |
| torneado | *torneado* (turning, books) | |
| pieza | 20 rows, e.g. *pieza en bruto* (stock, books) | |
| sujeción | 11 rows, e.g. *sujeción* (setup, books, low) | the es-3 card asks which word the clamping itself takes |
| refrigeración | *refrigeración por inundación* (flood coolant, agent) | |
| inserto | *inserto* (insert, books) | |

## fr

| Word | Leads to | Note |
|---|---|---|
| fraise | 18 rows, e.g. *fraise torique* (bull nose, books) | also the verb *fraiser*; the rows name the sense |
| fraiseuse | *fraiseuse* (mill, books) | |
| foret | 9 rows, e.g. *foret* (drill, books) | |
| porte-outils | **dead end** | the row has *porte-outil* (holder, books), singular; the plural finds nothing |
| fraisage | 7 rows, e.g. *fraisage périphérique* (contour, vendor) | |
| tournage | *tournage* (turning, books) | |
| pièce | 14 rows, e.g. *configuration de la pièce* (setup, books) | |
| serrage | 5 rows, e.g. *dispositif de serrage* (fixture, books) | |
| plaquette | *plaquette de coupe* (insert, books) | |
| liquide de coupe | *liquide de coupe* (coolant, books) | |

## it

| Word | Leads to | Note |
|---|---|---|
| fresa | 20 rows, e.g. *fresatura a spianare* (face, vendor) | *fresa* alone for *mill* (155) is a rejected sense in the IT vendor manual: the cutter, not the machine |
| fresatrice | **dead end** | the term *mill* (155) has no it row with the machine sense |
| trapano | *punta da trapano* (drill, termbase) | |
| porta utensili | **dead end** | the row has *portautensile* (holder, books), one word |
| fresatura | 9 rows, e.g. *fresatura a spianare* (face, vendor) | |
| tornio | **dead end** | the term *lathe* (382) has no it row |
| pezzo | 17 rows, e.g. *pezzo grezzo* (stock, books) | |
| serraggio | **dead end** | *setup* gives *piazzamento* (the installation); the clamping itself has no it row yet |
| refrigerante | *refrigerante* (coolant, vendor) | |
| inserto | *inserto* (insert, books) | |

## pt

| Word | Leads to | Note |
|---|---|---|
| fresa | 12 rows, e.g. *fresagem a puxar* (climb milling, termbase) | *fresa* alone for *mill* (155) is a rejected sense in the PT vendor manual, as in it |
| fresadora | **dead end** | the term *mill* (155) has no pt row with the machine sense |
| broca | *broca* (drill, termbase) | |
| porta-ferramentas | **dead end** | the agent row has *porta-ferramenta* (holder), singular |
| fresamento | 2 rows, e.g. *fresamento tangencial discordante* (conventional, books) | |
| tornear | *operação de tornear* (turning, termbase) | |
| peça | 13 rows, e.g. *fixação da peça* (setup, books) | |
| fixação | 6 rows, e.g. *fixação da peça* (setup, books) | |
| refrigerante | *refrigerante* (coolant, vendor) | |
| inserto | **dead end** | the row has *pastilha* (insert, termbase); *inserto* is the Brazilian word and finds nothing |

## ru

| Word | Leads to | Note |
|---|---|---|
| фреза | 6 rows, e.g. *резьбофреза* (thread mill, agent) | |
| сверло | *сверло* (drill, vendor) | |
| патрон | *патрон* (chuck, vendor) | |
| цанга | **dead end** | the term *collet* (120) has no ru row |
| деталь | *деталь* (part, vendor) | |
| станок | *станок* (machine, vendor) | |
| СОЖ | *СОЖ* (coolant, books) | |
| пластина | *сменная режущая пластина* (insert, agent) | |
| фрезерование | 5 rows, e.g. *торцевое фрезерование* (face, vendor) | |
| токарный | **dead end** | *turning* has *токарная обработка* (vendor); the adjective form finds nothing |

## pl

| Word | Leads to | Note |
|---|---|---|
| frezarka | **dead end** | the term *mill* (155) has no pl row |
| frez | 14 rows, e.g. *frezowanie planowe* (face, vendor) | the colloquial cutter word |
| wiertło | 2 rows, e.g. *wiertło punktowe* (spot drill, vendor) | |
| uchwyt | *uchwyt obróbkowy* (fixture, agent) | |
| detal | *obrócenie detalu* (flip, agent) | |
| frezowanie | 6 rows, e.g. *frezowanie planowe* (face, vendor) | |
| toczenie | *toczenie* (turning, vendor) | |
| chłodziwo | *chłodziwo* (coolant, books) | |
| imadło | *imadło* (vise, agent) | |
| płytka | *płytka skrawająca* (insert, agent) | |

## tr

| Word | Leads to | Note |
|---|---|---|
| freze | 14 rows, e.g. *satıh frezeleme* (face, vendor) | |
| matkap | *matkap* (drill, agent) | |
| frezeleme | 7 rows, e.g. *satıh frezeleme* (face, vendor) | |
| tornalama | *tornalama* (turning, vendor) | |
| uç | *kesici uç* (insert, agent), *uç açısı* (tip angle, app) | 6 more rows only contain the letters, e.g. *takım tutucu* (holder), *küçük çap* (minor diameter) |
| ayna | **dead end** | the term *chuck* (76) has no tr row; the search shows only *kaynak* (weld) and *aynala* (mirror), which contain the letters. *çene* (jaw, agent) is there |
| iş parçası | 2 rows, e.g. *iş parçası sıfır noktası* (work offset, books) | |
| soğutucu | **dead end** | it shows only *chill*, the mold insert; the coolant row is *soğutma sıvısı* (books) |
| kesici uç | *kesici uç* (insert, agent) | |
| takım | 4 rows, e.g. *takım boyu telafisi* (offset, books) | |

## nl

| Word | Leads to | Note |
|---|---|---|
| frees | 22 rows, e.g. *freeshouder* (holder, books) | |
| freesmachine | *freesmachine* (mill, books) | |
| boren | *universeel-diepboren* (peck, books) | |
| boor | *boor* (drill, books) | |
| werkstuk | 6 rows, e.g. *werkstukhouder* (fixture, termbase) | |
| opspanning | *opspanning* (setup, books) | |
| snijvloeistof | *snijvloeistof* (coolant, termbase) | |
| insteekplaatje | **dead end** | the row has *snijplaatje* (insert, termbase); the synonym finds nothing |
| draaien | 7 rows, e.g. *vlakdraaien* (face, books) | |
| gereedschapshouder | *gereedschapshouder* (holder, books, low) | |

## ja

| Word | Leads to | Note |
|---|---|---|
| フライス盤 | *フライス盤* (mill, books) | |
| ドリル | 5 rows, e.g. *ドリル* (drill, books) | |
| 旋盤 | **dead end** | the term *lathe* (382) has no ja row at all |
| チャック | *チャック* (chuck, books) | |
| 工作物 | **dead end** | the rows use *ワーク* (workpiece, books) and 部品 (part); 工作物 finds nothing |
| 切粉 | *切粉* (chip, books) | |
| 冷却水 | **dead end** | the rows use 切削油 and クーラント (coolant); 冷却水 finds nothing |
| エンドミル | 6 rows, e.g. *エンドミル* (end mill, books) | |
| 超硬チップ | **dead end** | the row uses *インサート* (insert, books); this compound finds nothing |
| 自動盤 | **dead end** | the term *lathe* (382) has no ja row; 自動盤 (automatic lathe) is the shop word for it |

## What the dead ends need

- **A term with no row in the language** — *lathe* (382) in de, es, it, pt, ja; *collet* (120) in ru; *chuck* (76)
  in tr; *mill* (155, machine sense) in it, pt, pl, ru, tr: a book or manual source, or a question card for a native reader
  ([questions/](../data/glossary/questions/README.md)). The ja row for *lathe* is empty although 旋盤 and 自動盤 are
  the shop words: it needs the source check, not the word.
- **A word the search cannot reach as typed** — hyphen or one-word spellings (*porta-herramientas*, *porte-outils*,
  *porta utensili*, *porta-ferramentas*), plural against singular, kanji against katakana (工作物 for ワーク),
  a synonym (*insteekplaatje* for *snijplaatje*, 冷却水 for 切削油, *soğutucu* for *soğutma sıvısı*): either a note row that names the other spelling,
  or a search that reads the note. The page search matches a term only inside a native term, never inside a note.
- **A sense the files do not give yet** — *serraggio* (it, the clamping itself), *fresa* alone for *mill* in it and
  pt (a rejected sense there: the cutter, not the machine). The files do give the cutter sense in nl (*frees*, MARKOV-1984 p. 206)
  and, with the row added here, in es.
- **The plural gap in the search itself**: typing a plural finds nothing when the row holds the singular
  (*porte-outils*, *fraises*). Fixing the search (a stem or prefix match) is a change of its own, not of this audit.

Every dead end above is a fact about the files as they are on 2026-12-26. A native reader who disagrees with a word
or a note here should say so on the glossary page or in an issue; the cards in
[questions/](../data/glossary/questions/README.md) are the way a word gets checked.
