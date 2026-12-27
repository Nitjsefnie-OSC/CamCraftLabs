---
issue: 1406
summary: "part A, point 5, the last piece of the issue: two new notes that take no points. `CAST-STEAM` names the narrowest place where two faces of the part face each other across sand thinner than 6 mm and says to push a vent there; `CAST-RELIEF` names the thinnest section that no feeder stands on or near and gives the relief pocket of one founder's practice on its far side. Both rest on one founder's practice read by the automatic subtitles of the videos, the limits are our own choices, and neither is a finding with points"
---

## CamCraftLabs#1406 - What a foundry teaches: the relief pocket and the steam in thin sand

**Decided.** Point 5 of part A, the last piece of the issue. Two new rules, both notes that take no points and change no verdict:

1. **`CAST-STEAM`, for `gravity-sand` only.** In a sand mold the sand between two faces of the part gets too hot in the pour, and the steam it gives off can damage the casting. The founder's practice is to push a vent where two faces face each other across thin sand. The check casts a ray outward from each face sample of the part, skipping the faces of a hole, and keeps the narrowest place where the ray meets another face that faces it back (the two normals within about 0.8 of anti-parallel) across sand thinner than `thin_sand_mm`. It gives one note naming that place, the width of the sand and the two faces. It says nothing of a hole: a hole under 19 mm is drilled after casting, the limit of `CAST-CORE-FLOAT`.
2. **`CAST-RELIEF`, for `gravity-sand`, `gravity-permanent` and `zamak-gravity`.** A thin section that no feeder stands on or near freezes first. The founder's practice for such a place is a relief pocket: a small pocket of metal in the mold on the far side of the section, which feeds it as it freezes. The check takes the places for a feeder on the part (the thickest place when no thick section has one), and gives one note for the thinnest section that is under `thin_below_share` of the section of the thickest feeder place and has no feeder on its face or within `fed_within_sections` of its own section. The note names the place, the wall and the face, and gives the relief pocket or padding the section thicker as advice. When the part has no feeder at all the rule says nothing: `CAST-RISER` is the one that speaks for a thick section with no feeder.

**Why.** The issue asks for few and sure findings, and point 5 is the practice of one founder with no second source. Under the issue's own rule for all of them, a limit without a second source is advice, never a finding with points, so both are notes and take no points. Each rule names the one worst place of the part, so a part gets a single note of each and the report stays short for somebody who casts for the first time.

**Sources, read on 2026-12-26.** All are videos by olfoundryman, read by their automatic subtitles; the videos themselves were not played. The subtitles show the practice; the exact words "relief pocket" and "far side" are our own phrasing, they do not appear in the transcripts that were read (33 transcripts were searched for them), and two further videos that were tried returned a rate-limit error (HTTP 429) and could not be opened, so they are not cited.
- [Casting the SR20 Throttle Body Part 1, Making the mould](https://youtu.be/NXtTfJ-FG70?t=549), at 9:09: thin sand between two metal faces traps steam in the pour, and a vent is pushed there.
- [Airport runway light frangible coupling](https://youtu.be/1L1RDNTR2n8?t=438), at 7:18: the steam trap between two metal faces.
- [Airport runway light frangible coupling](https://youtu.be/1L1RDNTR2n8?t=788), at 13:08: a feeder that had nowhere near enough metal.
- [Jaguar V12 Throttle Body](https://youtu.be/79WFEccqJAU?t=438), at 7:18: fine vents in the sand.
- [A Gravity diecasting journey Part 3, Complex and hydraulic](https://youtu.be/KUJDB1jnomg?t=371), at 6:11: a thin edge padded thicker so the feed metal could reach it.

**Our own choices.** `thin_sand_mm` of 6.0, a quarter of an inch: no source gives the width at which sand counts as thin. `thin_below_share` of 0.5 and `fed_within_sections` of 2.0: no source gives when a section counts as thin or how near a feeder must stand; the reach of 2.0 follows the 2 x of `CAST-JUNCTION`, the reach of a feeder. One note per part, the narrowest or thinnest place. The faces of a hole left out of `CAST-STEAM`, since such a hole is drilled. The note severity, so no points. The name "relief pocket" and its description.

**Dropped.**
- **Plaster and investment molds.** The issue is for casting in sand or a metal mold and says nothing changes for the other processes, so no rule was given to them.
- **A finding with points.** One person's practice with no second source is advice under the issue's rule for all of them.
- **A note for every thin place.** One note per part, the worst place, keeps the report short; the other places are of the same kind.
- **A hole in `CAST-STEAM`.** A hole under 19 mm is drilled after casting, so a narrow hole is no steam trap to vent.

**Cost to change.** The limits are in `data/mold/rules/CAST-STEAM.json` (`thin_sand_mm`) and `data/mold/rules/CAST-RELIEF.json` (`thin_below_share`, `fed_within_sections`); a source for a size or a share changes one number and the `numbers` text there. The geometry is in `crates/mold/src/cast_steam.rs` and `cast_relief.rs`, and the behaviour is held by `crates/mold/tests/cast_steam_relief.rs` with the made-up part `data/mold/test-parts/steam_slot`. The texts live in the ten `crates/mold/locales/*.json` files; each is keyed by the hash of its English, so a change to an English text means re-keying and re-translating it.
