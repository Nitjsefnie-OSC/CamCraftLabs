# mold finished

[All tools](../../README.md#utilities) · [Mold tool](mold.md)

A last look at a silicone mold that you have designed, before you make it (CamCraftLabs#961). It measures the bodies as they are and designs nothing:

- the thinnest silicone between the cavity and the outside,
- how near each rigid insert comes to the part, and whether silicone lies between them,
- whether the master is as much larger than the part as the shrinkage asks for.

Save each body as a file of its own (STEP, SolidCraft design or reader `.json`), all in the same coordinates:

```sh
mold finished --master master.step --silicone skin.step --insert shell.step --part part.step --shrink 0.5
```

For a block of 60 x 50 x 30 mm round a master of 30 x 25 x 22 mm, with a plate as an insert and a master that was not scaled, the first lines are:

```
block.json: thinnest silicone 8.00 mm, from the cavity at faces F.. near (..., 8.0) to faces F.. near (..., 0.0)
    it lies on 81 % of the master's surface; the cavity runs out at F... Each of these must be an opening, a parting face, a spout or a vent. Any other one is a hole in the mold
plate.json: 4.00 mm from the part at its nearest place, from faces F.. to the master's faces F..
the master is 1.0000 times the size of the part by volume (X 1.0000, Y 1.0000, Z 1.0000); a shrinkage of 2 % asks for 1.0200
```

| Option | Meaning |
|---|---|
| `--master` | the body that the silicone is poured over. Must be given |
| `--silicone` | a piece of silicone. Once for each piece: two halves, or a face coat and its backing |
| `--insert` | a rigid body in or behind the silicone. Once for each |
| `--part`, `--shrink` | the part as it should come out, and the shrinkage of the casting and the silicone together, in per cent (-10 to 10). Below 0 for a material that grows when it sets. The two go together |
| `--format` | `text` or `json` |

**The thinnest silicone** has no limit, because no source gives one for a layer of silicone inside a mother mold. The half inch of `RESIN-BOX` is the maker's advice for a poured block. The number is the straight distance from a cavity face, through the silicone, to the nearest face that does not meet the cavity. The pocket of an insert is such a face too, so the silicone in front of an insert counts.

**The faces that the cavity runs out at** are the ones that share a corner with it. Read the list: an opening, a parting face, a spout or a vent belongs there. The side of the block does not, and means that the mold has a hole. No thickness is measured to a face in this list.

**An insert** is a finding (`RESIN-INSERT`, costly) when it touches the part, cuts into it or is within 0.2 mm of it, when one body is inside the other, and when none of the `--silicone` bodies lies between the two. Without `--silicone` only the distance is given.

**The master** is a finding (`RESIN-SCALE`, costly) when its scale does not fit the shrinkage. A shrinkage can be a share of the casting's size (`1 + s / 100`) or of the mold's size (`1 / (1 - s / 100)`), and data sheets do not always say which, so both are accepted. The scale comes from the two volumes and may be off by 0.0005. The lengths along X, Y and Z may be off by 0.2 mm; when only they do not fit, the master is turned or stretched. A pouring stub on the master changes its volume, so compare the master without it.

**What it does not say.**

- Whether the silicone is thick enough. It shows the number and the place.
- A thin lip right at an opening or a parting face. Silicone always runs out to nothing there, so those faces are left out. A rounded edge between the opening and the top of the block does count, and then gives a small number.
- Distances to round faces are good to about 0.2 mm, because the reader's mesh lies up to 0.1 mm off them. Between flat faces they are exact.
- A cavity face counts only when all of it lies within 0.2 mm of the master. When it says a much smaller share of the master's surface than you expect, the mold was made from another master.
- Trapped air is [`mold air`](../mold.md), and the stretch to get the part out is [`mold stretch`](mold-stretch.md).

It is not in the Moldability panel yet. The decision is in [decisions/961-finished-mold.md](../decisions/961-finished-mold.md).
