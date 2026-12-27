---
issue: 1106
summary: "Czech completes both Machinability catalogs with the forms one, few (2 to 4) and many (the rest), derived as the Russian ones are; one word per thing in words/cs.json, the page offers Čeština, and four independent reads beside the English"
---

<!-- provenance: decision record for the Czech catalogs (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Czech, the second language with count forms

The format, the checks and the review of a catalog are decided in [1106-machinability-languages.md](1106-machinability-languages.md);
the derived `x.few` and `x.many` texts in [1106-russian-forms.md](1106-russian-forms.md). This file records what the
Czech PR adds.

**Decided.**

- *Three forms.* `findings::plural` gives Czech one for 1, few for 2 to 4, and many for every other whole number (0, 5,
  21, 22), after the public CLDR plural rules. In CLDR the "many" of Czech is the form of a fraction and "other" that
  of 5; our counts are whole, so the `x.many` text is the same text as `x.other`, and both are held.
- *A filled value comes in the nominative.* A side is an adjective of "strana" (horní, spodní, levá) in quotes, and a
  text puts a noun or a colon before a value, never a bare preposition. `tests/text_cs.rs` holds this.
- *Taps.* The plug, bottoming and taper tap are named by their lead (se středním, krátkým, dlouhým náběhem), because
  the shop words for a tap of a set count the taps and do not say the lead.
- *Style.* The polite imperative in instructions, noun phrases in labels; Latin units, a decimal point as in the other
  catalogs. A name the user types, a SolidCraft command and the names of the drawn jaw bodies stay English.
- *Words* are in `scripts/plugin-text/words/cs.json`: the word of `data/glossary/cs*.tsv` where it has one in this
  sense, else an agent's choice, marked `(agent)`.
- *The reads of item 4 ran inside this PR.* Three agents that did not translate read the texts beside the English: the
  findings in two halves, then the panel, with a second read of the texts that warn or limit. They found about 60
  faults of grammar, case and clearness and no reversed warning; the faults are corrected. A fourth
  agent read the corrected texts again and found four more faults of wording, also corrected. The catalogs say "not natively reviewed" until a native speaker reads them.

**Why.** After Korean, Czech and Polish have the largest glossaries of the languages that lack a catalog, and Czech
shows that a second language with forms needs only its rule and its texts.

**Dropped.** One text for few and many (`2 ohybů` is wrong). A decimal comma: a user copies the numbers into the
fields and into G-code.

**Cost to change.** A native speaker's correction edits the text and adds its id to `_reviewed`, and the tool never
replaces such a text.
