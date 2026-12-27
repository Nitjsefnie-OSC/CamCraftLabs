//! The texts of the bubble estimate (bubbles.rs, bubbles_cli.rs; CamCraftLabs#961).
//! Provenance: our own wording.

use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // `{liquid}` is the name of a material or `cli.bubbles.yours`, `{source}` its data sheet and
    // page or `cli.stretch.typed`, `{options}` a list of options (`--viscosity, --density`).
    ("cli.bubbles.gap", "An upright gap that starts at the surface of the liquid and is narrower than about {gap} mm is not filled down to that depth in this time by the liquid's own weight, even when the air can leave at the bottom. When liquid stands over the gap, its weight pushes too, and a narrower gap can fill."),
    ("cli.bubbles.limits", "This is an estimate for slow, round bubbles in a liquid that stays as thin as when it was mixed. It thickens during the pot life, so larger bubbles stay too. Many silicones get thinner while they are stirred or poured, and cold makes them thicker. Bubbles that cling to a surface are not covered, and neither are filled mixes (plaster, concrete, metal powder in resin), which can hold a bubble for good. Air that the shape traps is another check: mold air."),
    ("cli.bubbles.liquid", "{liquid}: {viscosity} cP, pot life {minutes} min, {density} g/cm3 ({source}), {depth} mm deep"),
    ("cli.bubbles.missing", "{liquid}: the estimate needs values that are not known. Give {options}"),
    ("cli.bubbles.number", "{option}: a number above 0"),
    ("cli.bubbles.pressed", "These are the sizes under {bar} bar above the atmosphere. In open air the same bubbles are {small} mm and {large} mm."),
    ("cli.bubbles.result", "From the bottom, a bubble smaller than about {small} mm does not get out before the pot life ends. One larger than about {large} mm can. Between the two it depends on how clean the bubble's surface is."),
    ("cli.bubbles.silicone", "--silicone {id}: not a silicone of materials.json (one of {list}); for another liquid give --viscosity, --pot-life and --density"),
    ("cli.bubbles.too_thin", "{liquid}: too thin, or too short a time, for this estimate: the bubbles rise too fast for the formula"),
    ("cli.bubbles.usage", "  mold bubbles --depth MM [--silicone ID] [--viscosity CP] [--pot-life MIN]
               [--density G/CM3] [--pressure BAR] [--format text|json]
      Estimates which small bubbles rise out of a silicone or a casting resin before its pot life
      ends, and how narrow a gap it still fills. --depth is how deep the liquid stands. The values
      come from --silicone (such as mold-star-30) or from the data sheet of your own liquid; a
      value that you type goes before the one of the table. --pressure is above the atmosphere."),
    ("cli.bubbles.yours", "your liquid"),
];
