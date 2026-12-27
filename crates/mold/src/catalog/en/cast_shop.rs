//! Texts of the casting checks of CamCraftLabs#1406: the floating core, the way of the feed, the
//! lug on a wall, the relief pocket and the steam in thin sand. Provenance: our own wording; the
//! sources are named in the rules and in docs/decisions/1406-casting-practice.md and
//! docs/decisions/1406-steam-and-relief.md.
use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // A sand core: a body of sand that forms a hollow in the casting. {held} is one of the four
    // cast_core.held texts and ends the sentence. {lift} is a weight in grams.
    ("cast_core.feeder", "Its free end lies below a feeder, where the metal stays liquid longest."),
    ("cast_core.held.both", "it is held at {n} openings"),
    ("cast_core.held.none", "it has no opening that could hold it or let the sand out"),
    ("cast_core.held.one", "it is held at one end only"),
    ("cast_core.held.same", "it is held at {n} openings, all on the same side"),
    ("cast_core.limit", "held at both ends, or supported at the free end"),
    ("cast_core.measure", "lift about {lift} g"),
    ("cast_core.what", "the hollow inside needs a sand core of about {cm3} cm3; the metal lifts it with about {lift} g, and {held}"),
    ("cast_core.why", "The metal weighs about {metal} g/cm3 and rammed sand about {sand} g/cm3."),
    // Added to the reason of a T junction: a lug or a rib that stands on a wall.
    ("cast_junction.lug", "A lug or rib about as thick as its wall can leave a dimple on the other side of the wall. That comes from the part, not from the gating: on one founder's plate, cast in a metal mold, gates and feeders made for it hardly solved it (video by olfoundryman)."),
    // The way of the liquid metal from a feeder to a thick section. {feeder} and {at} are points.
    ("cast_path.narrow", "From the best place for a feeder, near {feeder}, the way through the metal narrows to about {thick} mm near {at}. That place freezes first and cuts the thick section off, so make the way thicker up to the feeder."),
    ("cast_path.open", "From the place for a feeder near {feeder} the metal never gets thinner on the way, so a feeder there can help if it is near enough."),
    // A thin section that no feeder stands on or near: the relief pocket of one founder's practice.
    ("cast_relief.more", "The same founder padded a thin edge thicker so the feed metal could reach it, and raised a feeder that had nowhere near enough metal (video by olfoundryman). No second source was found; the thin share and the reach of a feeder are our own choice."),
    ("cast_relief.what", "the thin section near {at} (about {wall} mm on {faces}) has no feeder of its own. One founder's practice for such a place is a relief pocket on its far side: a small pocket of metal in the mold beside it that feeds the section as it freezes (video by olfoundryman)."),
    // Thin sand between two metal faces of the part traps steam in the pour: push a vent here.
    ("cast_steam.what", "the sand between {faces} is about {gap} mm wide. Thin sand between two metal faces gets too hot in the pour, and the steam it gives off can damage the casting: push a vent here, near {at}. One founder's practice (video by olfoundryman); a gap under {limit} mm is our own choice, no source gives a size."),
];
