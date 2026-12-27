---
issue: 1294
summary: "The ways to hold name soft jaws only where Show jaws can place them; a thin plate with a boss gets the plan's own line, and its Make it page stops"
---

## CamCraftLabs#1294 - no soft jaws in the advice that the drawing refuses

**Decided.** The ways to hold ask the placement of **Show jaws** (`jaws_soft::on_sides`) before they
name soft jaws. When it refuses, for whatever reason, the way is left out. A setup with no way left
shows the plan's own line, as before. No text is new.

**Why.** The advice asked for enough area on the two sides and for a part at least `min_grip` tall. It
did not ask how high the sides themselves are. A plate 2 mm thick with a boss 10 mm high is 12 mm tall
and has 80 mm² on each edge, so it was told to use soft jaws, and **Show jaws** then said that they
would touch 2 mm of the 3 that the settings ask for. The Make it page passed the advice on: hold the
edge of 2 mm in soft jaws, with the jaws at least 2.5 mm under the cut. Nobody can do that.

**A better closing direction.** The search for the closest two sides pairs only the 24 largest facets,
so on a disc with four slots it depended on rounding whether the jaws came to rest on the two corners
beside a slot: refused at 0 degrees, held at 17. When the jaws would not press opposite each
other (`Apart`), the placement now tries the directions flush with a straight edge of the convex outline
(`outline_rests`), but only those within 10 degrees of the first that open no farther. A part whose first
direction holds is not changed, and a part that would bend or is too low stays refused: a hat section in
sheet 5 mm thick would else be held on its diagonal.

**Cost.** The answer depends on the sizes of our 4 in jaws, as the drawing does. Soft jaws can be made
taller, so a part that could only be held high above the vise bed loses the advice. Of the stored parts
that is one setup of `turned_pin`, which keeps the chuck and the V jaws. The rating of `no_clamp`
with 49,000 triangles takes no longer than before.

**Dropped.** The other directions also where they open farther: `rib_tip_two_way`, a wall 2 mm thick
with a rib, would then be held on a diagonal, 8.1 mm across for sides 5 mm apart. A second, simpler
test of the height in the advice: two answers to one question had come apart here already. The words for tape and glue on such a plate: the plan's line names them.
