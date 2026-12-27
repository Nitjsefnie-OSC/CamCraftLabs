---
issue: 1436
summary: "a rib lower than it is wide, with the plate on both sides of it, is no wall of MOLD-WALL-VAR, however steep its sides are; a thick end whose step starts with a chamfer from the plate up keeps its finding, turned as well as straight"
---

## CamCraftLabs#1436 - a low rib with upright sides, and a turned thick end with a large chamfer

**Decided.** Two changes to the rule of CamCraftLabs#1322 (`wall_var/plate_rim.rs`):

- **A low rib is no wall.** Neither its width nor its height with the plate is a wall measure
  (`is_rib`, `is_rib_height`), whatever the slope of its sides. A rib is a band lower than it is
  wide, wider than the nominal wall and at most twice as wide (`RIB`), with the plate going on past
  both of its sides at the height that it has under the band. The plate must still be there 0.9
  nominal walls, or 0.9 heights of the rib if that is more, from the side (`PAST`).
- **A chamfer from the plate up is no low rim.** A side that leans in by more than 0.6 of the height
  it covers around its middle (`LEAN`) makes a band a low rim only when it does not lean in the same
  way from 0.05 to 0.35 of the height too (`FOOT`). So the turned end of the issue gives 2.00 to
  3.50 mm at both pulls, as the straight one does.

**Why.** CamCraftLabs#1183 and #1322 say that a rim lower than it is wide is no wall. The slope of
the sides was needed only to tell a rim at the end of a plate from the thick end of a plate, and a
band with the plate on both sides cannot be a thick end. The low rims of CamCraftLabs#1322 stand
upright on the plate and lean in higher up; a chamfer at the foot of a step starts at the plate.

Findings before CamCraftLabs#1405, on `main` and now (pp, 1 mm, pulls x and z, straight and turned
in 48 and 96 steps):

| Parts | Runs | Before #1405 | `main` | Now |
|---|---:|---:|---:|---:|
| Thick ends with a chamfer or slope at the foot or the top, 0.5 to 1.0 of the step | 1296 | 1063 | 751 | 916 |
| Low rims, the slope at other heights than in #1322 | 810 | 340 | 84 | 84 |
| Ribs, 1.2 to 4 times as wide as the plate is thick | 1350 | 680 | 680 | 285 |
| The same band 0 to 8 mm before the end of the plate, and at a step | 324 | 255 | 255 | 178 |
| Thick ends with draft, fillets and rounds | 552 | 377 | 377 | 377 |
| All stored parts, pulls x, y and z, pp and abs | 1326 | 300 | 300 | 300 |

All 165 findings that come back in the first row are of turned ends. The ribs that keep a finding are
higher than wide or more than twice as wide as the plate is thick.

**Dropped.**
- To call the end of the issue a low rim and take the finding from the straight part too: it is a
  thick end by CamCraftLabs#1063, and `main` reported it before CamCraftLabs#1405.
- A higher `LEAN`: the low rims lean in by 0.67 to 1.25, and a 45 degree chamfer by 1.0.
- To take any band with a lower face on both sides for a rib: a strip of the round outer face of a
  turned end has that too. So the sides must be beside the top of the band.

**Known limits.** A band within 0.9 nominal walls of the end of the plate counts as the thick end of
the plate and keeps its finding. A thick end with a chamfer of 0.6 of its step or more at the **top**
edge has the shape of a low rim of CamCraftLabs#1322, and gives no finding, straight or turned.

**Cost to change.** `wall_var/plate_rim.rs` and two calls in `wall_var/regions.rs`. The tests are in
`wall_var_low_rib.rs`.
