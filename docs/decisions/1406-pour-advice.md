---
issue: 1406
summary: "casting practice, part B: advice for a first pour in sand or a metal mold, under the findings and hints of Moldability; 17 steps, 6 safety lines first, no points and no change to a finding; no pouring temperature; both sides where sources differ; one founder's practice names the place in the video; which pages were read for the safety lines, and that \"nobody in line with the pour\" is our own conclusion from them. Also CamCraftLabs#1424, point 1: a thick section with its own free top is not said to be cut off"
---

## CamCraftLabs#1406 - Advice for the first pour

**Decided.** Part B.

1. **Steps, not findings.** `mold::pour::advice` gives the same steps for every part of a process: six safety lines, then eleven steps in the order of work. They have no severity, count nowhere and change no score. The plugin shows them in a tab of their own, **Pour**, the last one (under the list of the tab All a long table would leave that list only three rows, CamCraftLabs#1415); the page shows them after the findings. Each step is one line; a click opens its reason and its sources.
2. **Only for a sand mold (`gravity-sand`) and a metal mold (`gravity-permanent`, and `zamak-gravity`, which is poured into a metal mold too).** Not for plaster: its mold is dried and poured in another way, and no source was read for it. The shop report, the command-line tool and MCP do not have the advice, because it is for the person who pours and not for the shop.
3. **No pouring temperature**, and no time of our own for how long a casting stays in the mold: the steps say that no source here gives one for every part. The step for a metal mold names one founder's time for small castings, about 20 seconds, as that founder's practice only. A test refuses a temperature in the English texts.
4. **The safety lines stay first**, in every language, and a test asks for a public page on each.
5. **Where sources differ, the step gives both sides:** whether the metal goes through the feeder; a well or a smooth turn at the foot of the sprue; in which half the runner lies; whether green sand is dried. On green sand the advice takes the careful side for a first casting: dry the mold.
6. **What rests on one founder's practice says so**, and links the video at the second of the place.

**Safety lines and what supports them.** Pages read on 2026-12-26. The first was read as page images. The others were read through a tool that reports quotations from the page.

| Line | Sources |
|---|---|
| Everything that the metal touches is dry | [school handout, USD 263](https://www.usd263.com/vimages/shared/vnews/stories/4a97eb87b308e/Foundry%20Safety%5B1%5D.pdf); [sculpture course handout](http://www.rotblattsculpture.com/Articles/safety.html); [Foundry Management & Technology, molten metal splash](https://www.foundrymag.com/melt-pour/article/21927633/molten-metal-splash-and-furnace-refractory-safety); [Wikipedia, Sand casting](https://en.wikipedia.org/wiki/Sand_casting); the books of `CAST-DRY` |
| Dry sand under the pour, no concrete, no wet ground | both handouts; the 3 inches are theirs |
| Face shield, safety glasses, leather, no synthetic cloth, no open boots | both handouts; [guide of a furnace seller](https://metalcastingfurnace.com/pages/pages-safety-precautions-for-metal-melting-and-casting/); the boots also from one video |
| Nobody in line with the pour | the handouts say that spilled metal runs far and that only the pouring crew is in the area; a [foundry safety manual](https://www.safetymanualosha.com/foundry-safety-manual/) keeps people clear of the path of the ladle |
| No water near metal or on a metal fire; dry sand and a shovel ready | both handouts; the furnace seller's guide; the safety manual |
| Ventilation; a respirator with zinc or lead | both handouts; the furnace seller's guide |
| In the step of the trial closing: safety glasses and a dust mask when loose sand is blown out | the sculpture course handout (its points 9 and 10) |

**No page that we opened says in these words that nobody stands in line with the pour.** It is our own conclusion from the three sources in that row, and the opened step says so. The safety manual is a private site and not one of OSHA, although its address has that name; about five sixths of its text could be read. Neither it nor the furnace seller is an authority, so no line rests on one of them alone.

**The other sources.**
- [Pennsylvania State University, Sand Casting Design Rules](https://bpb-us-e1.wpmucdn.com/sites.psu.edu/dist/0/69073/files/2017/02/Trad_Casting_Rules_Santosh-2kkxcb8.pdf), pp. 1-11, read as page images: gating through the casting into a side riser (p. 6), the basin (pp. 8-9), against the well (pp. 9-10), the runner extension (pp. 10-11).
- [ASME MSEC2021-63823, runner extensions](https://par.nsf.gov/servlets/purl/10298884), 9 pages, read as page images: the first metal goes into the dead end of the runner.
- Wikipedia, [Permanent mold casting](https://en.wikipedia.org/wiki/Permanent_mold_casting) and [Riser (casting)](https://en.wikipedia.org/wiki/Riser_(casting)); [eFunda, Permanent Mold Casting](https://www.efunda.com/processes/metal_processing/permanent_mold.cfm).
- The books that the rules `CAST-WELL`, `CAST-RUNNER-END`, `CAST-GATING`, `CAST-RISER`, `CAST-VENT`, `CAST-COAT` and `CAST-DRY` already cite. Their pages were not read again for this.
- Videos by olfoundryman, at the places that `crates/mold/src/pour.rs` names. **They were read only by their automatic subtitles; no video was played.** What a hand shows without words is therefore not used. Each statement is in our own words.

**Could not be opened, and are not cited:** the Safe Work Australia guide on foundry work, a Navy foundry manual, a thesis of Pennsylvania State University on gating, and the safety sheet of an art school.

**Also decided: CamCraftLabs#1424.**
- **Point 1.** `CAST-RISER` told the second of two bosses that the thin plate between them cuts it off, although its own top is free. When the way to a feeder is too narrow, the check now looks straight up from the middle of the thick section. When the metal keeps at least 0.95 of the section all the way up to a face that looks up the pull with nothing above it, the finding names that top. The finding, its severity and its first sentence stay: turning it into a note would take a costly finding away, which is a decision of its own.
- **A short neck is not stepped over** (review of CamCraftLabs#1427). The metal is measured at least every 0.5 mm, on the way straight up and between the voxels of the searched way, and from the middle of the feeder's section up to its top as well. On the way straight up it is also measured square to the pull, because close under a top the nearest surface is that top; there a place is a neck only when the metal above it is wider, so a top with rounded edges is none. `main` had the fault too, on the searched way. Checked with 3200 bars that have a neck 1 to 6 mm high at all heights: no section below a neck thinner than 0.95 of it is told any more that the metal never gets thinner. A neck less than 0.5 mm high can still be missed.
- **Point 2 is left.** The way is found on voxels, and a wall under three of them cannot be told from its neighbour. Finer voxels near thin webs, or a search that needs none, means a second kind of grid with its own limits on memory and time in the browser and the plugin. That is not a small change. Silence is not a wrong answer there.

**Dropped.**
- **Steps that depend on the part**, such as where its thickest place is: the findings and hints say that.
- **A size for the vent holes and for the thin sand between two metal faces**: no source gives one.
- **The steps in the shop report.** A shop that casts does not need them.

**Cost to change.** A step is one line in `pour.rs` and two texts in `catalog/en/pour.rs`; every language needs the texts again. A new source is one file in `data/mold/sources/`. The reply of the plugin has the new optional field `pour`; its other fields are the same.
