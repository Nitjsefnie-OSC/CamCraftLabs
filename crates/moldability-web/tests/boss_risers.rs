//! The riser on the free top of a boss (CamCraftLabs#1424), on the page's own reader: the answer does
//! not depend on how many facets a round side has.
//! Provenance: our own test parts.

use findings::Severity;
use machinability_web::step;
use mold::{Settings, check};

#[test]
fn a_boss_gets_its_riser_however_coarse_its_facets_are() {
    for (part, places) in [
        ("parts/boss", 1),
        ("test-parts/boss_pair_far", 2),
        ("test-parts/boss_pair_near", 2),
        ("test-parts/boss_wall_far", 1),
    ] {
        let path = format!("{}/../../data/mold/{part}.step", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).expect("a stored part");
        let mut meshes = vec![("the page".to_string(), step::read(&text))];
        for off in [0.005, 0.01, 0.02, 0.04] {
            meshes.push((format!("{off} mm"), step::read_within(&text, off)));
        }
        for (mesh, brep) in meshes {
            let brep = brep.unwrap_or_else(|e| panic!("{part}, {mesh}: {e}"));
            let s = Settings {
                process: "gravity-permanent".into(),
                material: "aluminium-a356".into(),
                ..Settings::default()
            };
            let c = check("part.step", &brep, &s).expect("check");
            let risers = c.report.findings.iter();
            let costly: Vec<_> = risers
                .filter(|f| f.rule_id == "CAST-RISER" && f.severity != Severity::Note)
                .map(|f| f.what.as_str())
                .collect();
            assert!(costly.is_empty(), "{part}, {mesh}: {costly:?}");
            let feeders = c.cast.expect("the facts of a casting").feeders;
            assert_eq!(feeders.len(), places, "{part}, {mesh}: {feeders:?}");
        }
    }
}
