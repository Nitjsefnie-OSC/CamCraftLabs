---
issue: 961
summary: "mold bubbles gives two bubble sizes and a gap width from viscosity, pot life and density, as an estimate and not a finding; the reported specific gravity stands in for the liquid's density"
---

## CamCraftLabs#961 - Small bubbles and narrow gaps, from viscosity and pot life

**Decided.** A command of its own, `mold bubbles`, that takes a depth and a liquid and no part.

1. Two sizes, not one: Stokes' speed for a bubble whose surface does not move, and the speed of Hadamard and Rybczynski, one and a half times as fast, for a clean one. Which holds for a silicone is not known.
2. The viscosity is taken as constant at the data sheet's mixed value. It really rises, so the smaller size is a floor for what stays and the larger one is no promise.
3. It is no finding and has no severity: no source gives a bubble size that is allowed.
4. A missing value is named, and no number is given. It is never filled in from another product.
5. The reported specific gravity is used as the liquid's density. [961-silicone-grade-data.md](961-silicone-grade-data.md) says that the bulletin does not name its phase. The sizes go with one over the square root of the density, so 10 % off in the density is about 5 % in the size, much less than the space between the two sizes (22 %). `--density` replaces it.
6. Flow with a Reynolds number over 1 is refused. That cut is our own.
7. The same time and depth give the narrowest upright gap that the liquid runs through by its own weight (flow between two plates), with the air free to leave at the bottom. Wetting is left out.

**Why.** The issue asks for the smallest bubble that can rise out before the material sets, and for gaps too narrow to fill in that time. The three formulas are the usual ones of slow flow: Stokes (1851), Hadamard (1911) and Rybczynski (1911), and plane Poiseuille flow. They are written from general knowledge; no page was opened for them, so none is cited.

**Dropped.** An option of `mold air`: the bubble estimate needs no mesh, and that check says that it reads the shape alone. The depth from the part's height: it leaves out the silicone over the part, so it would give too small a size.

**Cost to change.** More grades need only rows in `data/mold/materials.json` with `mixed_viscosity` (cP), `pot_life` and `specific_gravity`. A viscosity that rises with time, or with temperature, needs data that the sheets do not give.
