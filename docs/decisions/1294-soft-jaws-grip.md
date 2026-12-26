---
issue: 1294
summary: "The grip of the soft jaws is what both jaws touch at the same places along them: a height and the length over which it holds"
---

## CamCraftLabs#1294 - the grip of the soft jaws, measured by place

**Decided.** `soft_contact::shared` measures the grip of the soft jaws at places along the jaws, from
the triangles of the faces that they press on. At each place it takes the height that both sides
have there. The grip is a height and a length that belong together: at every place over that length
both jaws touch at least that height. Of all such pairs it is the one with the largest height times
length, with each at least the grip of the settings (`min_grip`), and the length no more than the
width of the jaws. When there is none, the placement refuses with `LowGrip` and names the most
height that is shared over a length of `min_grip`.

- The sides are seen square to the jaws. A side that leans or is round counts as high as it stands,
  because the shop mills the block to it.
- A hole or a gap in a side does not count as height at the places where it is.
- The jaws stand in the middle of that length, with their top level with the top of what they
  touch there.

The docs say that the opening is taken over the whole part, so on a part longer than the jaws the
blanks can stand clear at their ends. The decision of #1366 now says "no new way to hold is needed".

**Why.** The reviews of #1366 found that the full stretches of the two sides over-report the grip
when each side is tall at a different place. The first form of this fix counted a face with its whole
height as soon as a face of the other side overlapped it. The reviews of #1421 showed that this
depends on how a modeller splits a side: a plate 2 mm thick with a lug flush with its edge is
normally one L-shaped face, and it was still drawn with 17 mm where 2 are shared. They also showed
that the height and the length did not belong together: 17 mm over 101.6 mm, for lugs 20 mm long.
A measurement by place has neither fault.

**What changes.** The stored `no_clamp` is named with 14.2 mm high and 32.2 mm long, and not with 30
and 56.16: its top slants down to both ends, so the two sides have 30 mm together at no place, and
the 56 mm only at the bottom. It is still drawn, and no expected finding changes.

**Dropped.** The whole face for sides that lean, to keep the 30 mm of `no_clamp`: it is the same
fault for a leaning side with a lug. The tallest height that is shared over `min_grip`: for
`no_clamp` that is a high grip over 3 mm of length, which says little about how the part is held.
Measuring the opening over the window of the blanks: the docs name that case, and the blocks are
milled from blocks that reach further in anyway. A new refusal text for "the two sides share no
length": `NoOutline` covers it.

**Cost to change.** One function (`shared`) and its tests. Between the corners of the faces the
places are 0.25 mm apart (more on a part longer than 500 mm), so on a slanted or round side the
length can be short by two such steps, never long.
