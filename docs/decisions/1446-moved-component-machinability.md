---
issue: 1446
summary: "Machinability rates a part in a moved or turned component in the component's own axes, so its place in an assembly does not change the rating, and puts the face names, points, jaws and cuts where it stands; parts of different components are rated side by side; a living hinge picked on a copy is refused with the part to pick it on; a sequence holds the mold of a moved part to the volumes of the mold in place"
---

## CamCraftLabs#1446 - Machinability in a moved component, and a hinge on a copy

**Decided.**

- The Machinability plugin rates a part in the axes of its component, not in those of the design. The
  tool directions are the part's own: a part that lies on its side in an assembly is not milled there.
- What SolidCraft or the user sees goes through the placement of the component (`placed.rs`): the
  faces that are matched by their place, the points in the reply, `near`, the jaws and the cylinders.
- One part, also when it is placed more than once, is exported with `file.export_step` without
  names, which gives it in its component's own coordinates. When the design has the jaws of **Show
  jaws**, or several parts, the bodies are named; they come where they stand and are taken back into
  their own axes.
- Parts of different components are put beside each other, 20 mm apart and on one floor. Bodies of one
  component, and all parts in components that are not moved, keep their places to each other.
- The fillet of a part in a moved component, and the offset of the walls of a slot or a hole, are made
  with `timeline.add`: a recorded feature has its points in the component's own coordinates on every
  SolidCraft. In a component that is not moved they stay `solid.fillet` and `solid.offset_face`.
- With a move that is not captured, the rating and the fixes work on the captured place, as SolidCraft
  does. **Show jaws**, and a fix of a design with drawn jaws, ask to capture the position first.
- Each cut of a corner relief names the part's body, also when it is the only one. Without a name,
  SolidCraft 0.60.2 refuses the cut of a part in a component (measured in CI with
  `fix-moved-relief`; 0.73.0 takes it).
- `component.list` replaces `file.export` in the commands that the plugin asks for. It is read each time
  the part is.
- Moldability refuses a living hinge that is picked on a copy, before it saves the settings, and names
  the parts to pick it on. It does not look for the same face on the part itself.

**Why.** Measured on SolidCraft 0.73.0 with the plugin of `main` (`e31d29a15`), on the test part
`sharp_corner` in a component that is turned a quarter turn and moved by (100, 0, 50): the four corners
were reported at their old places, none of the 11 faces got its name, a click on a finding was refused,
**Show jaws** drew both jaws round the origin, where the part is not, and then **Fix all sharp corners**
changed nothing. With two parts in two components, the moved one had no named face. A part that is placed twice
was rated once, and it still is.

The first version of this change read the part in the design's coordinates. The review measured what
that does on SolidCraft 0.61.0: with "top only", the test part `clean` got 9 or 10 false
`MACH-UNDERCUT` findings when its component lay on its side or upside down, and the four sharp corners
of `sharp_corner` were lost, while `main` gave the same rating at every turn. It also found that
**Widen the slot** and the drill fixes, which `main` does there, failed with "no face at": a plugin's
`solid.offset_face` takes its points in the component's own coordinates up to 0.62.0 and in the design's
later (CamCraftLabs#1382).

In one another, or one higher than the other, two parts hide each other's faces. Of the 36 pairs of 8
test parts, 29 got false `MACH-UNDERCUT` findings when they were laid over each other, as their own
coordinates have them, and all 36 at 1 mm from each other; at 10 mm and at 50 mm none did.

A hinge is found again by where its face is, and a check reads only the parts themselves. The number of a
face on a copy may be that of the same face on the part, but SolidCraft does not say so, and a hinge on
the wrong face gives a wrong answer with no warning.

The shrinkage of a mold is a scale about a point. With the wrong point the cavity moves. Measured with a
wrong point put in on purpose, 100 mm off along the pull: Make mold still said that the mold was made,
and the first half had 231957.019 mm³ in place of 231725.310. The sequence
`make-mold-moved-shrinkage` moves the part along the pull for this reason: a wrong point beside the part
moves the cavity within the block and changes no volume.

**Dropped.** Checking the hinge on the copy where it stands: `check` leaves the copies out
(CamCraftLabs#1382). Dropping the copies from the list of bodies: each click would then need the same
shorter list, which is the fault that CamCraftLabs#1382 had to repair in Moldability.

The probe of CamCraftLabs#1382 for the fixes: a scale and two measurements more for each fix, for
what the recorded feature gives without them. Rating the part in the design's coordinates and turning the
tool directions with it: the frame of the part and the setups look at the vertical axis of the file.

**Cost to change.** The reading is `component/read.rs`, and where the part stands is `placed.rs`. The rule
for a copy is in `copies.rs` of the Machinability plugin, which both plugins use. The tests are
`tests/placed.rs`, the sequences `moved-component*`, `component-on-its-side`, `component-tilted`,
`component-not-captured`, `two-moved-components`, `two-components-turned` and `copy-beside` of
Machinability, its package cases `fix-moved-*` (they run on 0.60.2 and on 0.73.0), and
`make-mold-moved-shrinkage` and the package cases `check-hinge-on-copy` and `check-hinge-beside-copy` of
Moldability.
