//! A short neck on the way of the feed (review of CamCraftLabs#1427): wherever it is, a thick
//! section below it is never told that the metal gets no thinner up to the feeder.
//! Provenance: our own test parts.

#[allow(dead_code)]
#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{UP, cut_box};
use findings::Severity;
use machinability::brep::Brep;

/// A plate 90 x 90 x 5 with a bar 30 x 30 on it, up to 60. From `z0` on, for `high` mm, the bar is
/// only a web 9 mm thick, `off` mm beside its middle.
fn necked(z0: f64, high: f64, off: f64) -> Brep {
    let (z1, web) = (z0 + high, [40.5 + off, 49.5 + off]);
    cut_box(
        [90.0, 90.0, 60.0],
        &[
            ([0.0, 0.0, 5.0], [30.0, 90.0, 60.0]),
            ([60.0, 0.0, 5.0], [90.0, 90.0, 60.0]),
            ([30.0, 0.0, 5.0], [60.0, 30.0, 60.0]),
            ([30.0, 60.0, 5.0], [60.0, 90.0, 60.0]),
            ([30.0, 30.0, z0], [web[0], 60.0, z1]),
            ([web[1], 30.0, z0], [60.0, 60.0, z1]),
        ],
    )
}

/// The reasons of the costly `CAST-RISER` findings whose faces all lie below `z`.
fn below(part: &Brep, z: f64) -> Vec<String> {
    let s = mold::Settings {
        process: "gravity-sand".into(),
        material: "aluminium-a356".into(),
        pull: UP,
        ..mold::Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    let low = |id: &usize| {
        let mut of = part.faces.iter().filter(|f| f.id == *id);
        of.all(|f| f.vertices.iter().all(|v| v[2] <= z + 1e-6))
    };
    let all = c.report.findings.iter().zip(&c.marks);
    all.filter(|(f, _)| f.rule_id == "CAST-RISER" && f.severity == Severity::Costly)
        .filter(|(_, m)| m.faces.iter().all(low))
        .map(|(f, _)| f.why.text.clone())
        .collect()
}

#[test]
fn a_short_neck_is_found_wherever_it_is() {
    // The part of the review first; then low, thin, beside the middle, and close under the top.
    for (z0, high, off) in [
        (18.0, 4.0, 0.0),
        (18.0, 1.0, 0.0),
        (25.5, 1.0, 4.0),
        (33.1, 2.0, 0.0),
        (40.7, 3.0, 4.0),
        (47.3, 1.0, 0.0),
        (52.0, 1.0, 4.0),
        (52.0, 6.0, 0.0),
        (56.5, 1.0, 0.0),
    ] {
        let at = format!("a neck {high} mm high from {z0}, {off} beside the middle");
        let found = below(&necked(z0, high, off), z0);
        assert!(!found.is_empty(), "{at}: no finding");
        for why in &found {
            assert!(!why.contains("never gets thinner"), "{at}: {why}");
            assert!(why.contains("narrows to about 9.0 mm"), "{at}: {why}");
            assert!(why.contains("cuts the thick section off"), "{at}: {why}");
        }
    }
}
