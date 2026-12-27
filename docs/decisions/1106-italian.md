---
issue: 1106
summary: "Italian completes both Machinability catalogs with the forms one and other; a setup is piazzamento, a corner angolo and an edge spigolo, the taps are named by their lead; one word per thing in words/it.json, and the page offers Italiano"
---

<!-- provenance: decision record for the Italian catalogs (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Italian, after Czech and Polish

The format, the checks and the review of a catalog are decided in [1106-machinability-languages.md](1106-machinability-languages.md).
This file records what the Italian PR adds.

**Decided.**

- *Two forms.* Italian takes one for 1 and other for every other number, 0 and 21 too, as English does, so
  `findings::plural` does not change. The CLDR form "many" of Italian is for whole millions, and no count here comes
  near one.
- *A corner is "angolo" and an edge "spigolo"*, never the other way round: a warning about a sharp corner must not be
  read as one about an edge. An angle in degrees is "angolo" too, or "inclinazione" beside a corner.
- *Two words where the glossary has one.* The glossary gives "mandrino" for the spindle and for the chuck. The chuck is
  "autocentrante" here, because a text about the holding of a part must not name the spindle.
- *Taps.* The taper, plug and bottoming tap are named by their lead (con imbocco lungo, medio, corto), as in Czech and
  Polish: "maschio conico" would be a tap for tapered threads.
- *A tap drill hole is "preforo per maschio"*, and "punta per il preforo" is the drill only.
- *A place of a finding is "posizione"*, never "punto": a column "Punti" beside "Penalità" would read as the points of
  the score.
- *No article before a filled value*, because its gender is not known: the text puts a noun, a plain preposition or a
  colon there. A side is an adjective of "lato". `tests/text_it.rs` holds both.
- *Style.* The reader is addressed with "tu", as in the Italian of Make Parametric. Latin units and a decimal point, as
  in the other catalogs. A name the user types and the names of the drawn jaw bodies stay English.
- *Words* are in `scripts/plugin-text/words/it.json`: the word of `data/glossary/it*.tsv` where it has one in this
  sense, else an agent's choice, marked `(agent)`.
- *The reads of item 4 ran inside this PR.* Four agents translated. Three that did not translate read every text beside
  the English, and those that warn or limit a second time; they corrected 31 texts. The PR's author, who translated only
  the 43 labels, then read the 864 texts with a word such as "not", "only" or "at least". One limit could be read
  backwards (`set.size`); no warning was reversed. The catalogs say "not natively reviewed" until a native speaker
  reads them.

**Why.** Italian has the largest glossary of the languages that lacked a catalog after Polish.

**Dropped.** A decimal comma: a user copies the numbers into the fields and into G-code.

**Cost to change.** A native speaker's correction edits the text and adds its id to `_reviewed`, and the tool never
replaces such a text.
