---
issue: 1352
summary: "MOLD-WALL-UNIFORM steps near each other or on unequal arms: each sample is measured squarely, a partial row compares the walls of each arm, and a step that misses an arm only by rounding joins the row of the whole pattern"
---

## CamCraftLabs#1352 - one row for each wall step of arms with near steps or unequal heights

**Decided.** Four changes in how MOLD-WALL-UNIFORM groups and measures the steps of repeated arms.

- **Each sample is measured squarely** (`crates/mold/src/readings.rs`). The ray of a sample on a flat
  ramp runs along the ramp's normal, so it is longer than the wall. Its length times the cosine of the
  slope is the wall, when the ray lands on a flat face that is not a ramp. CamCraftLabs#1184 did this
  only for two samples on one ramp, and only to compare them; now the text, the range and the
  comparison use it, for each sample alone. A curved or tapered wall has no flat face to measure from
  and reads as before.
- **A step on arms that differ can be a partial row too** (`Look::turns` in `crates/mold/src/partial.rs`).
  CamCraftLabs#1163 took only the steps on the same walls at every arm (`Place::Under`). An upper step
  stands on other walls where the step under it is low (`Place::Differs`), and gave a row per arm.
- **A partial row keeps the walls of each arm that it counts.** A sample is compared with the walls of
  its own arm, not with those of the arm that the row shows. The range goes up to the change shown.
- **A step that misses an arm only by rounding joins the row of the whole pattern** (`join_whole` in
  `crates/mold/src/partial/readings.rs`). At an arm at exactly the tolerance, one side of the wall read
  as over and the other as under.

**Why.** The four parts of the issue each gave extra rows, or walls that no arm has. Measured on 1280
generated parts (`sweep` in `crates/mold/tests/wall_step_near.rs`, an ignored test): the rows that name
walls which none of their arms has go from 477 to 0, and the rows from 5615 to 2931. The numbers of each
group are in the pull request. The fluted cup keeps its 11 rows. Of the 221 stored `.brep.json` parts, each
at the pulls +Z, +X and +Y, four change: two have a face at an angle to the flat side and now read the
wall squarely (15.27 mm on a 45 degree face is 10.80 mm), one gives a row for each pair of like steps, and
one moves by 0.01 mm.

**Dropped.** Joining every partial row that is near a whole pattern at like walls: on the fluted cup the
row of 7 flutes then went into a row of 16 that shows other walls, and a finding was lost. Closer wall
limits for that join: they kept the 10-place row of the cup and not the 7-place one. So the join asks
for the cause, a miss by rounding (`TIE_MM`), or a row that already claims every arm. Squaring the rays
of every sample over a flat face: the readings of the cup then changed with its position.

**Changes what CamCraftLabs#1163 dropped.** That decision left the steps on arms that differ as one
row each, because a row then named a height for arms that did not have it. With the walls of each arm in the
row, the tests of CamCraftLabs#1098 that stopped it pass.

**Cost to change.** `readings::square` serves the text, the range and the grouping: another measure
moves all three, and the tests of the arms and the cup pin them.
