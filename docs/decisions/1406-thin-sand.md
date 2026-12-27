---
issue: 1406
summary: "casting practice, part A, point 5, first half: new note `CAST-THIN-SAND` (sand only, no points) for a gap whose sand is under 0.9 of the metal on each side, at least twice as wide and deep as it is thick, and 1 mm or more; it names the place for a vent; one founder's practice with no second source; the relief pocket stays open"
---

## CamCraftLabs#1406 - Thin sand between two metal faces: push a vent here

**Decided.** A new rule, `CAST-THIN-SAND`, for `gravity-sand` only. It is a note, takes no points and has no measured limit. It gives the thickness of the sand and of the metal beside it, and the point where a vent helps. All gaps of a part are one note: the narrowest is named, and up to three others by their place.

The sand counts as thin when all of this is true:

- it is under 0.9 of the metal on each side (the metal is the smaller of the wall behind the face and the largest ball inside the part that touches the face there);
- the gap goes on by its own thickness to every side of some point, so it is at least twice as wide and twice as deep as it is thick;
- it is 1 mm thick or more.

**Why these measures.** No source gives a size, so all three are our own choice.

- *Compared with the metal, not a fixed size.* The sand takes up the heat that the metal beside it gives off. Per volume, sand warmed to the melting point of aluminium takes up about as much heat as aluminium gives off when it freezes (our own estimate, from usual handbook values). Each wall gives about half of its heat to each of its sides, so sand that is thinner than the walls gets hot right through. We ask for this on both sides, and for a tenth less, so that ribs with gaps as wide as themselves are silent.
- *Twice as wide and deep.* A shallow groove gives its heat and steam to the sand outside it. A hole is no gap between two faces, and a narrow one is drilled (`CAST-CORE-FLOAT`).
- *1 mm.* Under that no wire goes through, and the gap is that of a bend in sheet metal or of two bodies side by side.

**What is one place.** Thin sand that goes on without a break, however the CAD part cuts its walls into faces. Two gaps along one wall with an opening between them are two places, and each gets its own point for a vent (review of the PR, 2026-12-27; the first version joined all gaps that have a face in common). A gap that turns a square corner is one place for each straight stretch, although the sand goes on round the corner: an L-shaped slot gives two, and the gap round a square post in a square pocket gives four.

**Source.** [Video by olfoundryman](https://youtu.be/NXtTfJ-FG70?t=527), the place that the step "Push vents into the sand" of the tab **Pour** already names (CamCraftLabs#1427, read there by its subtitles on 2026-12-26). It was not read again for this. It is one founder's practice, and the texts of the rule say so.

**Checked.** All 221 stored parts, as aluminium in a sand mold, against `main`: every other finding and every score is the same. The PR lists the parts that get the note.

**Left open: the relief pocket** on the far side of a thin part that has no feeder. No second source was found, the place in the video is not written down anywhere in this repository, and the video could not be opened for this work. It needs the place in the video, and can then be a step of the tab **Pour**.

**Dropped.**
- **A finding with points.** The issue does not allow one without a second source.
- **A size for the vent.** No source gives one.
- **A place in the steps of the tab Pour.** Those steps are the same for every part (docs/decisions/1406-pour-advice.md).

**Cost to change.** The share is in `data/mold/rules/CAST-THIN-SAND.json`, the other measures are constants in `crates/mold/src/cast_sand.rs`. A source for a size changes one of them and the text of `numbers`, in every language.
