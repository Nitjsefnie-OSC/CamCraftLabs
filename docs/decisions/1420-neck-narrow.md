---
issue: 1420
summary: "The Make it page counts the neck between two rooms as a narrow place: the end mills are chosen with the walls round each floor measured by worksheet::necks of CamCraftLabs#1417, so a pocket whose only narrow place is a neck gets the small end mill, or the page stops"
---

<!-- provenance: decision record for CamCraftLabs#1420; our own text. -->
## CamCraftLabs#1420 - The neck is a narrow place in the choice of end mills

**Decided.** The Make it page chooses its end mills from the narrow places of the part
(`features::narrow`). Those places now include the neck between the walls round each floor,
measured with `worksheet::necks::least` of CamCraftLabs#1417: for every floor of every clamping,
the narrowest place between two of its walls is one more narrow place of the part. The floor
keeps its own median width as before; the neck is added, not put in its place. A pocket whose
only narrow place is a neck of 4 mm now gets the 1/8 in end mill when it is 9 mm deep, and the
page stops when it is 15 mm deep, because the 1/8 in end mill would have to cut deeper than
four times its size and the 1/4 in one does not go through the neck.

A round inside corner is no neck. The two walls of a corner of less than 60 degrees count as facing
each other, and they are nearest where the round of the corner starts: `2 R cos(angle / 2)` apart,
which is less than the `2 R` that an end mill has there. So `necks::least` counts two walls that run
into one round without a bend as at least `2 R` apart, when that round closes the corner between
them. In all other cases the distance itself counts: for an opening in the corner, for a round that
is flatter or wider than the slot it ends, and for a corner whose round is not a cylinder along the
tool. The share of the end mills (`worksheet/places.rs`) uses the same measurement.

A line that goes through metal is no neck. The sides of all faces at one level are measured against
each other, because a floor can be cut in several faces, so two pockets of the same depth are measured
too. A distance counts only when nothing stands in the line between the two points, 0.05 mm over the
floor. When metal stands in the shortest line between two walls, the other ends and the middles of the
two are tried, so a wall that is hidden only in part still counts. A side counts as a wall only when its
front looks at the floor: where two bodies lie on each other, as the two halves of a mold in one file,
the outer side of the other body shows its back.

**Why.** The page took the median width of the floor (`Floor::width`), and the probes on a floor
can all miss a short neck between two rooms: the median is then the width of a room. A part with
no other narrow place chose the 1/4 in end mill only and gave it the whole pocket; that end mill
does not go through a neck of 4 mm, and no line named the neck (CamCraftLabs#1420, found by
reading the code during the review of CamCraftLabs#1417). CamCraftLabs#1417 already measures the
walls round a floor for the share of the end mills (`worksheet/places.rs`), but the choice of the
end mills themselves saw no neck. The wall measurement does not depend on where the probes fall,
as the tests of CamCraftLabs#1417 showed for the share; the tests here show the same for the
choice: a block 80 x 50 x 20 with a two-room pocket, the neck 4 mm wide and 2 and 8 mm long at
nine places each, was wrong at all 18 places of both depths before this change. Without the rule for
round corners, a triangle with R3.75 in its corners stopped at 15 mm deep, though the 1/4 in end mill
has a radius of 3.175 mm (found in the review; `tests/worksheet_corners.rs`). Without the rule for
metal in the line, two pockets of R3.6 with a rib of 2 mm between them stopped at 15 mm deep (found in
the review; 43 of the 240 pairs in `tests/worksheet_ribs.rs` were wrong). On the 221 stored
`.brep.json` parts the page of every machinability part is unchanged, and the rule for round corners
changes none of the 221; the rule for metal in the line gives three files of two mold halves their
true stop reason back (they named a place of 3.18 mm that is not there); `boss_pair_near` now stops
at its real 3 mm between the bosses, which no end mill of the list gets into, and `boss_pair_far`
gives its pocket with the 5 mm neck to the 1/8 in end mill instead of the 1/4 in.

**Dropped.** Leaving out each pair of walls that ends on one round: a slot with a flat round at its
end would then lose its real width. Using the narrowest probe (`Floor::least`) instead of the median width: the probes
can all miss the neck, which is the fault this issue is about; the wall measurement is the one
that cannot miss it. Replacing the median width with the neck alone: the floor's own width is a
narrow place in its own right, a slot is narrow everywhere, so both stay. Computing each neck
once and sharing it with `worksheet/places.rs`: the rule is cheap (the pages of the 221 stored
parts took 80 s with it and 62 s without), and one call site more is simpler than a shared cache.

**Cost to change.** The neck is one more entry of the narrow list; taking it out again is one
chain and one argument of `features::narrow`. The rule for metal in the line is one function
(`necks::open`) and one condition in `necks::sides`.
