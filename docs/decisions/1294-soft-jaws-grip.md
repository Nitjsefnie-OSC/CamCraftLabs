---
issue: 1294
summary: "The grip of the soft jaws is what both jaws touch at the same places along them: a height and the length of the places that have it"
---

## CamCraftLabs#1294 - the grip of the soft jaws, measured by place

**Decided.** `soft_contact::shared` measures the grip of the soft jaws at places along the jaws, from
the triangles of the faces that they press on. At each place it takes the height that both sides
have there. The grip is a height and a length that belong together: the length is the sum of all the
places between the ends of the jaws where both touch at least that height. A gap between them (a
slot, a notch, the space between two teeth) is not counted, and does not end the grip. Of all such
pairs it is the one with the largest height times length.

The placement refuses with `LowGrip` unless the places reach over at least the grip of the settings
(`min_grip`), so that the part does not turn, and the height is at least `min_grip`. Where the places
are shorter together than `min_grip`, the height counts by that share, so there is never less contact
than `min_grip` times `min_grip`. The refusal names the most height that counts so.

- The sides are seen square to the jaws. A side that leans or is round counts as high as it stands,
  because the shop mills the block to it.
- A hole or a gap in a side does not count as height at the places where it is.
- The jaws stand in the middle of the places that have the height, with their top level with the top
  of what they touch there. Only when less than half as much lies between their ends there as at the
  best place do they stand at that one, for example at one of two pairs of lugs far apart.

The docs say that the opening is taken over the whole part, so on a part longer than the jaws the
blanks can stand clear at their ends. The decision of #1366 now says "no new way to hold is needed".

**Why.** The reviews of #1366 found that the full stretches of the two sides over-report the grip
when each side is tall at a different place. The first form of this fix counted a face with its whole
height as soon as a face of the other side overlapped it. The reviews of #1421 showed that this
depends on how a modeller splits a side: a plate 2 mm thick with a lug flush with its edge is
normally one L-shaped face, and it was still drawn with 17 mm where 2 are shared. They also showed
that the height and the length did not belong together: 17 mm over 101.6 mm, for lugs 20 mm long.
A measurement by place has neither fault.

The first measurement by place took one stretch without a gap. The third review showed what that
does: a slot 8 mm wide in the middle of a plate 160 mm long moved the jaws from the middle to one
half, and a gear was refused with "0 mm", because each tip of a tooth is shorter than `min_grip`.

**What changes.** The stored `no_clamp` is named with 14.2 mm high and 32.2 mm long, and not with 30
and 56.16: its top slants down to both ends, so the two sides have 30 mm together at no place, and
the 56 mm only at the bottom. It is still drawn, and no expected finding changes.

**Dropped.** The best place for the jaws at any price: a slot a little out of the middle would push
them to one end of the part for a few mm of length. A length of at least `min_grip` for the sum: a
gear of module 1.5 has two tips of about 1.1 mm on each jaw, and the full height of the gear on them.
The whole face for sides that lean, to keep the 30 mm of `no_clamp`: it is the same
fault for a leaning side with a lug. The tallest height that is shared over `min_grip`: for
`no_clamp` that is a high grip over 3 mm of length, which says little about how the part is held.
Measuring the opening over the window of the blanks: the docs name that case, and the blocks are
milled from blocks that reach further in anyway. A new refusal text for "the two sides share no
length": `NoOutline` covers it.

**Cost to change.** One function (`shared`) and its tests. Between the corners of the faces the
places are 0.25 mm apart (more on a part longer than 500 mm), so on a slanted or round side the
length can be short by two such steps. The height of a step is a lower bound also where one shared
stretch ends and another begins within it; only a side whose faces cover each other, as seen from the
jaw, can cross itself within a step and count a little too much there.
