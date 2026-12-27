---
issue: 1424
summary: "a thick section whose own metal keeps its thickness straight up to a free top counts as one that an open riser can stand on: `CAST-RISER` is a note there and `mold make` stands a riser on that top; a way of the feed that the voxels are too coarse for is searched once more with four times as many"
---

## CamCraftLabs#1424 - A riser on the free top of each boss, and the way of the feed through thin webs

**Decided.**

1. **The free top counts.** The thick faces of a solid boss are its sides, and its small top is often not one of them. `CAST-RISER` looked for a place on the thick faces only and said that no open riser can stand there. Now it also looks straight up from the middle of the thickest place. When the metal keeps at least 0.95 of that section all the way up to a face that looks up the pull with nothing above it, the riser stands there.
   - The finding is then the note that each section with a riser gets, and not the costly one. `mold make` gets the place too and stands a riser on it.
   - Thick sections under one top share one riser.
   - The facets of a round side can make the reading of one place too large, and a STEP file on the page has fewer facets than a stored part. So the way up is compared with the thickness that the mesh has at that place, and a place that measures less than 0.8 of its reading does not count. The wall of a boss with a hole is as thick all round, so a place under a riser that stands already goes first.
   - A neck on the way up, a top under other metal and a slanted top do not count, as before.
2. **Finer voxels, once, and only when needed.** When the first voxels (about 80,000 in the box round the part) cannot tell the way, it is searched on about 320,000. The limits do not change: a wall under about three voxels across is still not spoken of, and each thickness is still measured on the mesh.

**Why.** Point 1 is what the issue asks for. The costly finding was wrong in its first sentence: a user can see that the top of the boss is free. Point 2 closes the gap that the issue reproduces, a 6 mm web on a part of 120 x 80 x 60 mm that is turned by 45 degrees.

**Dropped.** Voxels fine enough for every web: the number of voxels grows with the third power of the fineness, and the check also runs in the browser and in the plugin. A large part with a very thin web still gets no sentence about the way, and the finding itself stays.

**Cost to change.** `FINER` in `crates/mold/src/cast_path.rs` is the one number. The parts in `crates/mold/tests/cast_practice.rs` and `cast_neck.rs` hold the behaviour.
