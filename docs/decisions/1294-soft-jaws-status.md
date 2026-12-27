---
issue: 1294
summary: "The soft jaws status fits the three rows of the panel with a side that has no name and numbers to a micron, in every language"
---

## CamCraftLabs#1294 - the soft jaws status fits the panel in every language

**Decided.** The soft jaws status text (`status.jaws.soft`) is short in all eleven languages, so it
fits the three status rows of the panel (`plugin_panel::STATUS_ROWS`) in the worst case: a side with
no name — the coordinate form of `directions::label`, such as `(0.34, 0.00, 0.94)` — and numbers to a
micron, such as `123.456`. The test
`the_soft_jaws_status_fits_the_panel_with_a_long_side_and_numbers` holds that worst case, and the
`bottom-front` side and the `bottom` side with eight-digit numbers, in every language. The text keeps
its meaning: the soft jaws, the side they are drawn on, that they are blanks the shop mills to the
part's shape, and the grip height and length.

**Why.** The NIT of the review of #1366 (left open by #1421) found that with the side `bottom-front`,
a grip of `12.345` and a length of `77.354`, English and Romanian need four rows, and with a side
that has no name English, Romanian, Russian and Swedish need four rows even with short numbers. The
length is what gets cut; the reply still has it. The panel shows a fixed three status rows, so the
fix is to shorten the text, not to add a row. This is the last leftover of the reviews of #1366 that
needs nothing new; the other one — the refusal text that did not name the reason "the two sides
share no length" — is done on `main` already (#1441, for #1440, added the refusal `Apart` and its
text in all eleven languages).

**Dropped.** A fourth status row: `STATUS_ROWS` is the shared `plugin-panel` constant the Moldability
panel uses too, and the host draws about three rows and scrolls the rest, so a fourth row could be
hidden and the change would reach the other panel. Putting the numbers first in the sentence: that
would cut the "blanks the shop mills" clause instead of the length, which is the half of the status
the review of #1366 asked for. Cutting the side name: it is what says which setup the jaws are on.

**Cost to change.** The eleven texts and one test. The ten translations are not read by a native
speaker — each locale file says so in its `_note` — so a native reader may rephrase them; the test
holds the fit, not the wording. A direction set that gives a side label longer than the coordinate
form, or numbers longer than a micron, would need the texts short again; the test names the cases it
holds.
