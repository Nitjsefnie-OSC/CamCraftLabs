//! The texts of the way of the melt inside the part (fit_flow.rs, gate_weld.rs, make_cli.rs;
//! CamCraftLabs#1471). Provenance: our own wording.

use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    ("cli.make.measured", "--measured-ratio is for an injection mold"),
    // `{path}` is `fit.flow.inside` or `fit.flow.path`, `{places}` a list of points (x, y, z) in mm,
    // `{what}` one of `fit.flow.above`, `.within`, `.measured.above` and `.measured.within`.
    // A test shot is a shot into a real mold to see how far the melt comes.
    ("fit.flow.inside", "The melt's way inside the part is about {len} mm from the gate, {ratio}:1 as length over wall, added up piece by piece"),
    ("fit.flow.last", "{what}. Last to fill, by this way: {places} mm. This is geometry, not a flow simulation: it knows no pressure and no cooling."),
    ("fit.flow.measured.above", "{path}, above the {lim}:1 that your own test shot reached (measured), so the mold may not fill"),
    ("fit.flow.measured.limit", "{lim}:1, measured"),
    ("fit.flow.measured.number", "mold fit: the measured flow ratio is a number above zero"),
    ("fit.flow.measured.within", "{path}, within the {lim}:1 that your own test shot reached (measured)"),
    ("fit.flow.straight.gate", "MOLD-FLOW: the gate is not on the part, so the way inside the part is not known; the straight line from the gate is used, and it can go through the air"),
    ("fit.flow.straight.mesh", "MOLD-FLOW: the part's mesh is open or has faces inside the part, so the way inside the part is not known; the straight line from the gate is used, and it can go through the air"),
    ("fit.flow.straight.thin", "MOLD-FLOW: a wall is too thin for the grid, or the part is more than one body, so the way inside the part is not known; the straight line from the gate is used, and it can go through the air"),
    // These three stand in the reason of the gate's place; `{flow}` is `gate.reason.flow`.
    ("gate.reason.flow.measured.over", "{flow}, above your measured {max}:1 (see MOLD-FLOW)"),
    ("gate.reason.flow.measured.within", "{flow}, within your measured {max}:1"),
    ("gate.reason.measured_too_far", "wall {t} mm: the thicker candidates (up to {max} mm) have a flow path above your measured ratio"),
    ("gate.weld.inside", "Weld-line risk: the melt splits round the hole at {hole}, about {d} mm across, and the fronts meet again behind it from {from} to {to}; worked out along the ways inside the part, from geometry only, not a fill simulation"),
];
