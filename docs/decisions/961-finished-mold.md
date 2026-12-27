---
issue: 961
summary: "mold finished measures the bodies of a finished silicone mold; the thinnest silicone is a number with no limit, and only an insert without silicone before the part (RESIN-INSERT) and a master of the wrong scale (RESIN-SCALE) are findings"
---

## CamCraftLabs#961 - A look at a finished silicone mold

**Decided.** A command of its own, `mold finished`, that takes each body of the mold as a file.

1. The thinnest silicone is shown with its place and has no limit and no severity. No source gives a least thickness for a layer inside a mother mold; `RESIN-BOX` (1/2 in) is for a poured block.
2. It is the least distance from the cavity to a face of the same silicone that shares no corner with the cavity. At an opening or a parting face the silicone always runs out to nothing, so a distance to those faces says nothing. They are listed instead, because a hole in the wall of the mold looks the same to the geometry.
3. The distance must run through the silicone: it leaves the cavity face and reaches the other face from behind. So the wall of a step beside the opening, with air between, does not count.
4. A face of the silicone is a cavity face when all of it lies within 0.2 mm of the master and looks into it. The direction keeps the outside of a very thin skin apart from its inside.
5. `RESIN-INSERT` is costly when an insert is within 0.2 mm of the part, when one body is inside the other, or when no silicone lies on the shortest way between them. An insert with silicone in front, however thin, is no finding; its distance is shown. The whole way is looked at, not points on it; less than 0.001 mm of silicone counts as none, because that is the rounding of the files.
6. `RESIN-SCALE` is costly when the scale does not fit the shrinkage that the user types. The shrinkage may be counted from the casting or from the mold, and both answers are accepted: at 5 % they are 1.0500 and 1.0526. The volumes of the exact surfaces give the scale to 0.0005 (our own cut); the lengths along X, Y and Z may be off by 0.2 mm.
7. When no silicone lies on the master, the command stops with an error. Numbers from bodies that do not belong together would mean nothing.

The 0.2 mm is twice the deflection of the reader's mesh, one for each of the two bodies.

**Why.** CamCraftLabs#961 asks for these three measures on the bodies as made, with a limit only where a source gives one.

**Dropped.** Rays from the cavity along its normals: beside a slanting outside they read too thick, and they miss a corner. The largest ball in the silicone: it goes to nothing at every opening. One file with all bodies: the reader does not keep their names, so the tool would have to guess which one is the master. A finding for the thin number under some limit of our own.

**Limits.** A rounded edge between the opening and the top of the block counts as a face behind the cavity and gives a small number. A thin lip at the parting face is not measured. The master must stand in the same coordinates as the silicone.

**Cost to change.** The plugin's silicone process can call `finished::finished` with the bodies of the open design. A limit needs a source and one line in the rule table.
