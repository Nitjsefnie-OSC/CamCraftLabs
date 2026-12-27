# mold bubbles

[All tools](../../README.md#utilities) · [Mold tool](mold.md)

Which small bubbles rise out of a mold silicone or a casting resin before its pot life ends, and how narrow a gap it still fills (CamCraftLabs#961). It needs no part, only how deep the liquid stands:

```sh
mold bubbles --silicone mold-star-30 --depth 50
```

```
Smooth-On Mold Star 30 (grade reference): 12500 cP, pot life 45 min, 1.12 g/cm3 (Smooth-On, Mold Star 15 SLOW, 16 FAST, 30 technical bulletin, PDF p. 1, ...), 50 mm deep
From the bottom, a bubble smaller than about 0.50 mm does not get out before the pot life ends. One larger than about 0.62 mm can. Between the two it depends on how clean the bubble's surface is.
An upright gap that starts at the surface of the liquid and is narrower than about 0.50 mm is not filled down to that depth in this time by the liquid's own weight, even when the air can leave at the bottom. When liquid stands over the gap, its weight pushes too, and a narrower gap can fill.
```

The fast grade of the same series, Mold Star 16 FAST (pot life 6 min), keeps bubbles up to 1.34 mm at the same depth.

| Option | Meaning | Default |
|---|---|---|
| `--depth` | how deep the liquid stands, mm: for a silicone the part and the layer over it. The gap width is for a gap that starts at the surface, not for one under that layer | must be given |
| `--silicone` | a silicone of [the material table](silicone-grade-data.md) | none |
| `--viscosity` | mixed viscosity, cP (the same as mPa·s) | the table's value |
| `--pot-life` | pot life, min | the table's value |
| `--density` | density of the liquid, g/cm3; the net weight and the volume on the label give it | the table's specific gravity |
| `--pressure` | pressure while it sets, bar above the atmosphere: adds the size of the same bubbles in open air | none |
| `--format` | `text` or `json` | `text` |

For a silicone that is not in the table, and for a resin, type the three values of its data sheet. When one is missing, the command names it and gives no number. Do not take it from another product of the same hardness: the viscosity can be twice as high.

**What it works out.** A small bubble rises at `g d² ρ / (18 μ)` when its surface does not move (Stokes), and at `g d² ρ / (12 μ)` when the surface is clean and moves with the liquid (Hadamard and Rybczynski). The bubble that just gets from the bottom to the top in the pot life gives the two sizes. A liquid runs down between two upright plates at `g w² ρ / (12 μ)` when only the liquid between the plates pushes, which gives the width of a gap that goes from the surface down the whole depth.

**What it does not say.**

- The liquid thickens during its pot life, so larger bubbles stay too. The smaller number is the firmer one: bubbles under it stay.
- A data sheet gives one viscosity, normally at 23 °C. Many silicones get thinner while they are stirred or poured, and cold makes them thicker.
- Bubbles that cling to the master or the mold wall make the small pits on a casting. They are not covered.
- Plaster, concrete and metal powder in resin can hold a bubble for good. Do not use this command for them.
- The formulas are for one round bubble away from walls. Close to a wall, or among many others, it rises at a different speed.
- A gap of a part that lies under a layer of silicone fills at a narrower width than the number says, because the layer pushes too. The command does not work out that width, so do not turn down a slot of such a part on this number alone.
- Wetting is left out. It can help or stop the liquid in a very narrow gap.
- Degassing before the pour takes bubbles out, and the estimate does not count it. Air that the shape traps is `mold air`.

The sources of the three formulas, with their sections, and the decision are in [decisions/961-bubble-estimate.md](../decisions/961-bubble-estimate.md).
