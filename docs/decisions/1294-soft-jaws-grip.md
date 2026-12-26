---
issue: 1294
summary: "The soft jaws count a face with its whole height only when a face of the other side lies opposite it, so the grip is what the two jaws really share (the review of #1366)"
---

## CamCraftLabs#1294 - the grip the soft jaws share, over the faces that lie opposite

**Decided.** The grip of the soft jaws is the stretch of the tool direction the two sides of the
part reach over the faces that lie opposite each other, measured in `soft_contact::shared_up`: a
face of one side counts with its whole height only when a face of the other side overlaps it along
the jaws and in height by more than `TOUCH` — it has a face opposite it; a face with no face
opposite (a lug tall at a different place along the jaws) does not count. The two sides' stretches
are then crossed as before, and the placement refuses with `LowGrip` when the shared stretch is
under the grip of the settings (the review's part: 2 mm shared against 3, refused with 2). The
docs sentence that said the blanks touch the part at its outermost points only now says the
opening is taken over the whole part, so on a part longer than the jaws the blanks can stand
clear at their ends; and the "nothing new is needed" wording of the decision of #1366 now says
"no new way to hold is needed".

**Why.** The two reviews of #1366 (2026-12-26T10:17Z) left this open at the merged head: the old
code intersected the full stretches of the two sides, so when each side is tall at a different
place along the jaws it reported a grip the two jaws never share together (the review's part:
15 mm reported where 2 mm are shared, and a part that should be refused was drawn). The rule the
reviews asked for — the two sides must lie opposite each other, as `pair_jaws` does with
`pair.shared()` — is what a face now needs to count. A leaning or round side still counts with its
whole face when it lies opposite the other side over the stretch (the docs say so, and the stored
`no_clamp` keeps its 30 mm high grip: its two slanted faces lie opposite each other over 56.16 mm).
The new grip is never larger than the old one, so no part that keeps a genuine shared grip loses
it, and the button's answer changes only where the old number was wrong.

**Dropped.** Measuring the grip at each place along the jaws and taking the tallest shared stretch
(the strict reading of "what both jaws touch"): it lowers the stored `no_clamp` from 30 mm to
about 28 mm, because its slanted tops stand tall at different places along the jaws, and the docs
say a leaning side counts with its whole face — the shop mills the block to it. Measuring the
opening over the blanks' window instead of the whole part, to make the blanks touch the part on
long tapered parts: it would re-measure the geometry for a case the docs can name, and the blocks
are blanks the shop mills from further-reaching blocks anyway; the docs sentence now says it. A
new refusal variant naming "the two sides share no length": the `NoOutline` text already covers
it, and the reason texts in the ten languages are for the maintainer to price.

**Cost to change.** A face counts with the box of its vertices, as the old code did: a face whose
outline folds over itself can count a stretch it does not reach at one place — the same optimism
the old code had, and the refusal keeps it on the safe side only when no face lies opposite at
all. Changing the rule to the strict per-place reading later is one function (`shared_up`) and
its tests.
