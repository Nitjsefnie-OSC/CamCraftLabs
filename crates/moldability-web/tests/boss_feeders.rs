//! The feeders of a boss with a hole (CamCraftLabs#1424), read from its STEP file: the page and the
//! command line mesh the part differently, and both have to ask for a riser on its top.
//! Provenance: our own test part.

use findings::Severity;
use machinability::brep::Brep;
use mold::Settings;

fn stored(name: &str) -> String {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/mold/parts");
    std::fs::read_to_string(format!("{dir}/{name}")).expect("a stored part")
}

/// The severities of the `CAST-RISER` findings, and how many feeders there are.
fn risers(part: &Brep, process: &str) -> (Vec<Severity>, usize) {
    let s = Settings {
        process: process.into(),
        material: "aluminium-a356".into(),
        ..Settings::default()
    };
    let c = mold::check("boss", part, &s).expect("check");
    let all = c.report.findings.iter();
    let found = all.filter(|f| f.rule_id == "CAST-RISER");
    let feeders = c.cast.expect("the casting facts").feeders;
    (found.map(|f| f.severity).collect(), feeders.len())
}

#[test]
fn both_sides_of_a_boss_are_fed_from_its_top_however_it_is_meshed() {
    let step = stored("boss.step");
    for deflection in [0.005, 0.01, 0.02, 0.05, 0.1] {
        let part = machinability_web::step::read_within(&step, deflection).expect("a STEP file");
        for process in ["gravity-permanent", "gravity-sand"] {
            let (severities, feeders) = risers(&part, process);
            let at = format!("{process}, {deflection} mm: {severities:?}, {feeders} feeders");
            assert_eq!(severities, [Severity::Note, Severity::Note], "{at}");
            assert_eq!(feeders, 1, "one riser on the one top: {at}");
        }
    }
}
