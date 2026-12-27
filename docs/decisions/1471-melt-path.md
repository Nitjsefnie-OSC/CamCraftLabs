---
issue: 1471
summary: "MOLD-FLOW follows the melt inside the part (the least sum of length over wall on cells), a ratio measured in a test shot takes the place of the production limit, and a part the method cannot read keeps the straight line with a note"
---

## CamCraftLabs#1471 - The way of the melt inside the part

**Decided.** This takes the place of the straight line in [233-mold-shot-clamp.md](233-mold-shot-clamp.md).

1. The ratio of MOLD-FLOW is the least sum of length over wall from the gate to the place that is reached last, over all ways inside the part. That the ratios of the pieces are added is from M. Hansen, "Plastics Molding: The Path of Least Resistance", Medical Design Briefs, December 2014, https://www.medicaldesignbriefs.com/component/content/article/21092 (read 2026-12-27). The article gives no limit per material, so the limits stay those of `materials.json`.
2. The ways run over cells of a quarter to a half of the nominal wall, larger in a part with more than about 30 000 of them. The wall at a cell is measured on the mesh and not in cells: the shortest line through it between two faces that look away from each other, and no more than the largest ball that fits there. Without the ball the root of a rib counted as thick as the rib is high, and the ratio came out up to 30 % too low.
3. On bodies worked out by hand (plate, U, slit, ring, step in thickness, ribbed plate; as they stand and turned) length and ratio are within 3 %.
4. A measured ratio takes the place of the production limit, for the finding and for the choice of the gate. The texts name it as measured. A path above it stays a warning: a fill test decides.
5. When the mesh is open, a wall is thinner than the cells, or the gate is not on the part, the old straight line is used and a note says so with the reason.
6. The finding says that it is geometry and no flow simulation: no pressure and no cooling.

**Why.** The straight line passes through the air: in a U or a deep box it is shorter than any way the melt can take, so a part that does not fill could pass.

**Dropped.** Tetrahedra: they need a mesher, which is a new dependency. The voxels of the hints (`flow.rs`): their walls are as coarse as the voxels.

**Limits.** The least sum is the easiest way, so it is not the worst case: melt that hesitates at a thin wall is not seen. Weld lines are looked for only behind holes that go through along the pull, and a hole smaller than a cell is not seen. The candidates for the gate are still ranked by the straight line, because all of them are measured. `mold check --machine` has no gate, so it has no MOLD-FLOW.

**Cost to change.** The method is in `melt.rs`, `melt_grid.rs`, `melt_ball.rs` and `melt_weld.rs`, and only `fit_flow.rs`, `gate_weld.rs` and the choice between two gates call it.
