---
issue: 1322
summary: "the width of a low rim on one face of a plate, and the height of the rim with the plate, are no wall of MOLD-WALL-VAR: the plate under the rim is the wall; a rim that goes on through the plate as one wall, the short thick end of a plate, and a band whose sides lean in no more than draft, a fillet or a round does keep their findings"
---

## CamCraftLabs#1322 - the width of a low rim on one face of a plate is a lip on the plate

**Decided.** Two measures of a low rim on one face of a plate are no wall of `MOLD-WALL-VAR`, in
the new `wall_var/plate_rim.rs`:

- The width across the rim is left out of the regions, as the width of a low foot ring under a cup
  is left out (CamCraftLabs#1284): a measure thicker than the nominal wall whose rim does not go on
  through the plate as one wall (`rises::past_a_plate`, so the rim of a wheel and the uneven rims of
  CamCraftLabs#1194 and #1213 keep their measures), and which is across a band that ends near by:
  from the middle of the measure one of the sixteen ways square to it (every 22.5 degrees) finds the
  part ending near by, meets a face nearly square to the way (within about 41 degrees, `SQUARE`)
  whose chord along the measure is not wider than the measure and at least two thirds of it wide
  (`BAND`), and finds the way down meeting the bottom of the part nearly square at least the
  nominal wall below the measure, the whole height of the band less than the nominal wall and the
  width together. The width of the band's top tells a rim from a slot or notch in the bottom of the
  part: the rim slopes to a tip 0.8 times as wide as its foot, so its top is nearly as wide as the
  measure across it; the wall of a slot is much less -- half the measure under the thick base of a
  channel (CamCraftLabs#1365), whose base keeps its finding. A side of the rim must also lean in by
  more than 0.6 of the height it covers around the middle of the rim (`LEAN`), see below. The thicknesses left out are kept
  by `taper::Pairs::rim_widths`, each with the skin on top of its rim.
- The height of the rim with the plate is **not reported**: a region is no wall when it is that
  height (`plate_rim::is_rim_height`), neither by the ball that fills it nor by the section shortcut
  (`solid::is_wall_earlier`), nor by the added measure of CamCraftLabs#1053 (`regions.rs`): every
  measure of it is thicker than the nominal wall, it stands on a column whose top is narrower than
  the measure and wider than the rim is high -- the width of the top of the column is the least
  chord of its skin through the sample, or one of the two ways across the band of the skin, along
  its nearest edge and square to it (`Skins::across_widths`), where the least chord is cut short by
  the end of the part near the sample and the top of a rim along a long part ends with the part --
  and a rim of that width, whose top is a skin of the measure, is left out as a lip on the plate. A
  region is a wall by a taper only when the taper leads up to it from a thinner wall
  (`rises::rises_to`, CamCraftLabs#1183): the slope of a low rim leads to no wall.

**A thick end or a low rim** (reviews of CamCraftLabs#1405). By its numbers alone a thick end is a low
rim: an end 2.85 mm long on a plate of 2 mm, 1 mm higher than the plate, is 1.43 times as wide as the
plate is thick and 0.35 of its width high. The shape of the sides tells them apart. The sloped side of
a rim of CamCraftLabs#1322 leans in by 0.67 to 1.25 of the height it covers, all through the middle of
the rim. A molded thick end has sides with draft (5 degrees are 0.09), a fillet at the foot of the step
and rounded edges on top. A fillet widens the foot and a round narrows the top, so the widths there say
nothing about the side between them. The lean is therefore measured on each side for itself, from 0.35
to 0.5 and from 0.5 to 0.65 of the height, and both must be more than 0.6. A fillet leans in below the
middle and is steep above it, and a round the other way about: also when the radius is the whole height
of the step, one of the two is at most 0.47 (from the circle: (0.134 - 0.063) / 0.15). So the finding of
CamCraftLabs#1063 wins for an end whose step has draft, a fillet or a round, and a rim at the other end
of the plate does not take it away. A rib on a plate, with the same steep sides, keeps its finding too,
as before CamCraftLabs#1322. Measured against `main`: 1560 runs of thick ends (seven sizes, draft of 0
to 5 degrees, a fillet of 0 to 1 mm, a round of 0 or 0.3 mm, straight and turned, two pulls) all give the
result of `main`, 1104 of them a finding; of the 1008 runs of low rims of the issue 789 had a finding and
none has one now; the 2352 runs of wheels, uneven rims and cups are the same as on `main`.

**Stored parts.** All `*.brep.json` parts of `data` and `crates`, pulls x, y and z, pp and abs, at 1 mm:
no finding is lost and none is new. Two parts change, at pulls x and y only, to the result that
`main` gives at pull z:

- `medallion`: `2.95 to 6.00 mm` to `2.95 to 5.60 mm`. 6.00 mm is the height of the 3 mm wide and 2 mm
  high rim with the plate, the height of a low rim; 5.60 mm is the raised center.
- `turned-diagonal`: `10.00 to 20.00 mm` to `12.00 to 20.00 mm`. 10 mm is the thickness of the block
  beside a pocket 8 mm deep, lower than it is thick; 12 mm is the floor. The same block without the
  corner reliefs keeps `10.00 to 20.00 mm`, as on `main`.

**Why.** The issue measured the sweep of CamCraftLabs#1252: a plate of 1.5, 2 or 2.5 mm with a rim
1.2 to 1.7 times as wide as the plate is thick, sloped to a tip 0.8 times as wide, gave on 336 runs
per height the findings below, of the rim's width and of the height with the plate:

| Height of the rim, of its width | Its width | Its height with the plate |
|---|---:|---:|
| 0.4 | 109 | 156 |
| 0.5 | 98 | 126 |
| 0.75 | 300 | 0 |

CamCraftLabs#1183 ruled that a rim lower than it is wide is no wall and named "the width of some
low rims that the ball fills by itself" as a known limit; the issue shows it is not only some. The
ball fills the height of the rim with the plate by itself — the rim stands on the plate, and the
plate under the rim is the wall, as #1183 ruled — so the height with the plate is no wall either,
and the examples of the issue ask for both: 1.44 to 2.22 mm on a plate of 1.5 with a rim 1.8 wide
and 0.72 high is the plate and the rim, and 2.00 to 2.40 mm on a plate of 2 with a rim 2.4 wide and
1.2 high is the plate and the rim. CamCraftLabs#1068 left out the height of a rim only while its
top was narrower than the nominal wall, so a rim 1.3 times as wide as the plate is thick kept both
findings. A rim that goes on through the plate as one wall is no lip: the wheel and the uneven rims
keep their findings, and so does the short thick end of a plate (CamCraftLabs#1063) — it has no rim
whose width is left out, and the pairing of `is_rim_height` fails on it.

**Dropped.**
- A half turn of ways, asked for both orders of the two skins: the way up to the top of the rim was
  not tried in 4 or 6 of the 24 poses of a part, and those poses kept the finding.
- Any narrowing at all as the sign of a rim: half a degree of draft on the step of a thick end took
  its finding away. The narrowing from the foot to the top, more than 0.22 of the height: a fillet of
  1 mm, or a round of 0.3 mm on the top edge, did the same.
- The height of a rim paired with a width left out anywhere on the part: a low rim at one end of a
  plate took the finding of a thick end at the other. A pairing by distance missed heights, for the
  samples of the width are few on a low foot.
- Leaving out the height measure by measure, as CamCraftLabs#1068 does for a narrow rim
  (`rim::is_ledge`): the local geometry of the height column of a wide low rim is that of a thick
  end of a plate — a band on a plate — and no per-measure test tells them apart. The region test
  pairs the height with the width left out as a lip.
- The least way out of the measure alone (the first form of `across_rim`): a measure low on the band
  finds the bottom of the plate nearest, whose chord along the measure is the whole plate, and the
  measure was kept — the k=1.7, h=0.75 runs of the sweep kept their width finding this way.
- The chord of the face met without the square gates: from the middle of the height of a thick end
  of a plate a way at 45 degrees to its side meets the side at 0.71 of square and passed for the top
  of a band, and the rod of two diameters of `wall_var_solid.rs` lost its finding; the way down
  across a solid part meets a side at a slant and measures a slant, not the material below.
- A share of the nominal on the way down: the way down of a measure high on a tall rim is twice the
  nominal wall, and a cap would keep its width.

**Known limits.** A short solid rod of two diameters, sampled high on its thick section, can still
lose its finding: the chord of a face as wide as the measure slants to a little less than the
measure, and the short part passes the low test. The 60 mm rod of the tests keeps its finding — the
way down reaches the bottom far below the part. A rim whose top slopes more than about 41 degrees is
not left out and keeps its finding. So does a low rim or a rib whose sides lean in by less than 0.6 of
their height (31 degrees) around its middle: a rib 2.55 mm wide and 1.02 mm high with straight sides, on a plate of
1.5 mm, gives 1.50 to 2.52 mm. A thick end with a fillet of more than about 1.2 times the height of its step can
still be taken for a low rim: such a fillet slopes as a rim does. A band that
slopes evenly from its foot to its top, also at 20 degrees, keeps its finding for the same parts as
before: the width is measured between parallel skins, so the rule sees a rim only by the straight
part at its foot. A rim whose top is less than two thirds as wide as the measure across it is
not left out and keeps its finding.

**Cost to change.** `wall_var/plate_rim.rs`, one condition in `is_wall_earlier`
(`wall_var/solid.rs`), the gate of the added rule and the led gate in `wall_var/regions.rs`, one
field in `wall_var/taper.rs`, one method in `wall_var/skin.rs`. The tests are `wall_var_plate_rim.rs`, `wall_var_thick_end.rs` (with
a sweep of its own) and the `low`, `wheel`, `uneven` and `cup` lines of `wall_var_rim_sweep.rs`.
