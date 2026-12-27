---
issue: 1440
summary: "Soft jaws hold a gear with an odd number of teeth by three tips of the same width, one half way between two, when the part is solid between them; everything else that has nothing opposite stays refused, and the refusal says that the part could turn"
---

## CamCraftLabs#1440 - one tip against two in the soft jaws

**Decided.** The rule of CamCraftLabs#1294 stays: the grip is what both soft jaws touch at the same
places along them. One case is added, in its own function (`soft_tips::between`), and it is asked only
when the two sides share nothing at one place. It holds the part when all of this is true:

- One jaw touches one tip, and the other jaw touches two.
- The one tip lies in the gap between the two, and the point half way between the two lies on it.
- The three tips have the same width. A tip may look 10 % narrower than the widest one, because it may
  lean by the 25 degrees within which the outline lets a jaw press on a side.
- The two tips are at least the grip of the settings (`min_grip`) apart, from middle to middle, and
  all three fit in the width of the jaws.
- The part is a solid body between the three tips (`soft_body`). It is cut square to the tool at each
  corner of the held height, and in every cut:
  - the ways from the one tip to the two others lean no more than 25 degrees, the same limit as for a
    side that a jaw presses on;
  - the triangle between the three tips is solid. Only the space between the two tips may reach into
    it, at most a third of the way from jaw to jaw, the share of air that plain jaws allow
    (CamCraftLabs#1290);
  - a hole in that triangle, such as a bore, has material round it that is everywhere at least as thick
    as the hole is wide.
- The height is the band that all three tips have. It counts as in CamCraftLabs#1294: where the jaw
  that touches less touches less than `min_grip` of length, only by that share.

What has nothing opposite and is not this case is refused with a new reason, `Apart`: the soft jaws
would not press on the part opposite each other over at least the grip, so it could turn between
them. Before, this was `LowGrip` with 0 mm, or `NoOutline`, which says that the sides are cut or too
small. What is this case but is not solid between the three tips is refused with the reason `Bends`.

**Why.** With an odd number of teeth the tip of a tooth lies opposite the middle of a gap. The jaw
on that side touches one tip, and the other jaw the two tips beside the gap. The force of the one tip
passes half way between the two, so each of them takes half of it, and nothing turns the gear.
The geometry for 9 to 23 teeth of modules 2 to 6, 15 mm thick, tips 0.7 modules wide:

| module | one tip, mm wide | the two tips, middle to middle, mm | held | refused, too wide for the vise (101.6 mm) |
|---|---|---|---|---|
| 2 | 1.52 to 1.71 | 6.81 to 7.50 | 9 to 23 teeth | - |
| 3 | 2.28 to 2.56 | 10.21 to 11.25 | 9 to 23 teeth | - |
| 4 | 3.04 to 3.42 | 13.61 to 15.00 | 9 to 23 teeth | - |
| 5 | 3.91 to 4.27 | 17.44 to 18.75 | 9 to 17 teeth | 19, 21 and 23 teeth |
| 6 | 4.76 to 5.13 | 21.18 to 22.51 | 9 to 15 teeth | 17 to 23 teeth |

**Why solid.** The one tip presses between the two others, as in a bending test. A sheet, a rim or a
spoke gives way there. In a solid triangle the force runs straight from the one tip to the two others,
and a triangle cannot fold. Where a bore lies in the way the force goes round it, through walls at least as thick as
the bore is wide: that is a block with a bore and not a bow. For the gears above the largest bore that
is held is 0.32 of the root diameter: 4.2 mm for 9 teeth of module 2, 13.4 mm for 13 teeth of module 4,
24 mm for 15 teeth of module 6. When in doubt the rule refuses: a gear with a larger bore, with spokes,
with pockets that leave a thin rim, or with a hole from the side at the held height is not drawn, also
when a careful shop could hold it.

**Dropped.** The same width as the only sign of a solid part: a hat section with a crown as wide as its
flanges has it, and the jaws would press it flat. Straight lines between the tips that are solid, and
nothing more: a thin strap with low pads and two thin legs have such lines, and bend. Counting any place of one side that lies between two places of the other: the stored
`sheet_bracket`, a channel, would then be drawn with its base on one jaw and the ends of its two
legs, 0.5 and 1.5 mm wide, on the other, and the legs would bend. Going back to the full stretches of
the two sides, which drew these gears before: it also drew the lugs at different places that
CamCraftLabs#1294 refuses.

**Cost to change.** One function and its tests, one refusal and its text in each language. Not
covered, and refused: a tip that slants along the jaws (a helical gear with an odd number of teeth),
when the three tips have no band in common, and a tip that a modeller stores as several faces, of
which a jaw reaches only some. The rule looks at the balance of the forces only, not at how much force a
tooth takes; the CamCraftLabs#1294 rule does not either.
