---
issue: 1471
summary: "MOLD-FLOW follows the melt inside the part (the least sum of length over wall on cells), a ratio measured in a test shot takes the place of the production limit, and a part the method cannot read keeps the straight line with a note"
---

## CamCraftLabs#1471 - The way of the melt inside the part

**Decided.** This takes the place of the straight line in [233-mold-shot-clamp.md](233-mold-shot-clamp.md).

1. The ratio of MOLD-FLOW is the least sum of length over wall from the gate to the place that is reached last, over all ways inside the part. That the ratios of the pieces are added is from M. Hansen, "Plastics Molding: The Path of Least Resistance", Medical Design Briefs, December 2014, https://www.medicaldesignbriefs.com/component/content/article/21092 (read 2026-12-27). The article gives no limit per material, so the limits stay those of `materials.json`.
2. The ways run over cells of a quarter to a half of the nominal wall, larger in a part with more than about 30 000 of them. The wall at a cell is measured on the mesh and not in cells: the shortest line through it between two faces that look away from each other, and no more than the largest ball that fits there. Without the ball the root of a rib counted as thick as the rib is high, and the ratio came out up to 30 % too low. A cell whose centre is outside the part still counts when a thin piece of the part passes through it: its place is the middle of that piece. Two neighbours are joined when a ray between them stays inside the part, or when both see the point in the fold between their two walls. With the centres alone, a wall that leans and is about as thick as a cell had gaps, and the ratio of a thin box came out up to 55 % too high, with a wrong last place and no note.
3. On bodies worked out by hand (plate, U, slit, ring, step in thickness, ribbed plate, open boxes with walls of 1.2 to 2 mm and a draft of 0 to 5 degrees; as they stand and turned) the ratio is within 3 %.
4. A measured ratio takes the place of the production limit, for the finding and for the choice of the gate. The texts name it as measured. A path above it stays a warning: a fill test decides.
5. When the mesh is open, the cells do not follow the whole part, or the gate is not on the part, the old straight line is used and a note says so with the reason. The cells follow the part when the melt reaches every body, every corner and every face (or a point one cell away on that face), and when the sums at two points of one face differ by no more than the way along the face. No share of the surface may be missed: the 1 % that was allowed at first hid thin tails and small second bodies.
6. The finding says that it is geometry and no flow simulation: no pressure and no cooling.

**Why.** The straight line passes through the air: in a U or a deep box it is shorter than any way the melt can take, so a part that does not fill could pass.

**Dropped.** Tetrahedra: they need a mesher, which is a new dependency. The voxels of the hints (`flow.rs`): their walls are as coarse as the voxels. A refusal of every wall thinner than a cell: it would refuse most large thin boxes, and gaps came at walls as thick as a cell too. Smaller cells: twice as fine is eight times as many.

**Limits.** The least sum is the easiest way, so it is not the worst case: melt that hesitates at a thin wall is not seen. Weld lines are looked for only behind holes along the pull, through ones and blind ones on a thin floor, and a hole smaller than a cell is not seen. The candidates for the gate are still ranked by the straight line, because all of them are measured. `mold check --machine` has no gate, so it has no MOLD-FLOW.

**Cost to change.** The method is in the `melt*.rs` files of the crate, and only `fit_flow.rs`, `gate_weld.rs` and the choice between two gates call it.
