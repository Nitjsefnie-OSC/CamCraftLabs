---
issue: 1446
summary: "Machinability names the part's bodies in its STEP export too, so a part in a moved component is rated, held and fixed where it stands, and a copy is left out of the file; a living hinge picked on a copy is refused with the part to pick it on; a sequence holds the mold of a moved part to the volumes of the mold in place"
---

## CamCraftLabs#1446 - Machinability in a moved component, and a hinge on a copy

**Decided.**

- The Machinability plugin exports with `file.export_step` and the names of the part's bodies, always, as
  the Moldability plugin does since CamCraftLabs#1382. **Check part**, **Show jaws**, **Make it**, **Export
  report** and the fixes share this export (`component/show_jaws.rs`, `export`).
- A copy of a part (`Body1 (Part:2)`) is left out of that file. The list of bodies that the plugin works
  with keeps the copies, because a finding's row names a body by its place in that list. The round, the
  hole and the radius fixes still take a design with one body and count the copies.
- The round of a part in a moved or turned component is made with `timeline.add`, from the feature that
  its test already uses, with the points in the component's own coordinates. In a component that is not
  moved it stays a `solid.fillet`. `frame.rs` moves from the Moldability plugin to this one, and both use it.
- Each cut of a corner relief names the part's body, also when it is the only one. Without a name,
  SolidCraft 0.60.2 refuses the cut of a part in a component (measured in CI with
  `fix-moved-relief`; 0.73.0 takes it).
- `component.list` replaces `file.export` in the commands that the plugin asks for. It is read for a
  design with more than one body of the part, and before a round.
- Moldability refuses a living hinge that is picked on a copy, before it saves the settings, and names
  the parts to pick it on. It does not look for the same face on the part itself.

**Why.** Measured on SolidCraft 0.73.0 with the plugin of `main` (`e31d29a15`), on the test part
`sharp_corner` in a component that is turned a quarter turn and moved by (100, 0, 50): the four corners
were reported at their old places, none of the 11 faces got its name, a click on a finding was refused,
**Show jaws** drew both jaws round the origin, where the part is not, and then **Fix all sharp corners**
changed nothing. With two parts in two components, the moved one had no named face. A part that is placed twice
was rated once, and it still is.

`timeline.add` takes a feature as the design file holds it, so its points are in the component. With the
new export and the points of the design, each test of a round was refused, so **Fix all** changed nothing
(measured on 0.73.0). `solid.fillet` in a plugin's call takes the points of the component up to 0.62.0 and
those of the design later (CamCraftLabs#1382); the recorded feature is the same on all of them, and needs
no probe. `solid.cylinder` takes a place in the design. `solid.offset_face` picks faces as `solid.fillet`
does, so on 0.60.2 to 0.62.0 the slot and the drill size fixes can be refused in a moved component; the
plugin then changes nothing and gives SolidCraft's reason. This last part is from reading the source of
0.62.0 and 0.73.0, not measured.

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

The probe of CamCraftLabs#1382 for the round: a scale and two measurements more for each fix, for
what the recorded feature gives without them.

**Cost to change.** The export is one function; the round is `partial::feature`. The rule for a
copy is in `copies.rs` of the Machinability plugin, which both plugins use. The tests are the sequences `moved-component`, `moved-component-hole`,
`moved-component-slot`, `two-moved-components` and `copy-beside` of Machinability, its package cases
`fix-moved-round`, `fix-moved-relief` and `fix-moved-shorten` (the release build runs them on 0.60.2), and
`make-mold-moved-shrinkage` and the package cases `check-hinge-on-copy` and `check-hinge-beside-copy` of
Moldability.
