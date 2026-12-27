//! What a foundry teaches, part A point 5 (CamCraftLabs#1406): the relief pocket for a thin
//! section that has no feeder of its own, and the steam that thin sand between two metal faces
//! traps. Each has a made-up part where it must speak and common parts where it must be silent.
//! Both are notes: each is one founder's practice with no second source, so neither takes points.
//! Provenance: our own test parts; the sources are named in the rules' files.

mod common;
#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, cut_box};
use findings::{Finding, Severity};
use machinability::brep::Brep;
use machinability::reader;
use mold::Settings;
use mold::score::Verdict;

const UP: P = [0.0, 0.0, 1.0];
const STEAM: &str = "CAST-STEAM";
const RELIEF: &str = "CAST-RELIEF";

fn found(part: &Brep, process: &str, material: &str, rule: &str) -> Vec<Finding> {
    let s = Settings {
        process: process.into(),
        material: material.into(),
        pull: UP,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    c.report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

fn sand(part: &Brep, rule: &str) -> Vec<Finding> {
    found(part, "gravity-sand", "aluminium-a356", rule)
}

fn stored(path: &str) -> Brep {
    reader::load(&common::data(path)).expect("a stored part")
}

/// The block 60 x 60 x 40 with a slot `gap` wide, open at the top: in a sand mold the sand fin
/// that formed the slot stands between two metal faces of the part.
fn slotted(gap: f64) -> Brep {
    let w = gap / 2.0;
    cut_box(
        [60.0, 60.0, 40.0],
        &[([30.0 - w, 10.0, 20.0], [30.0 + w, 50.0, 40.0])],
    )
}

#[test]
fn thin_sand_between_two_faces_asks_for_a_vent() {
    let f = sand(&slotted(4.0), STEAM);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(
        f[0].severity,
        Severity::Note,
        "one founder's practice is advice"
    );
    let what = &f[0].what;
    assert!(what.contains("about 4.0 mm"), "{what}");
    assert!(what.contains("push a vent here"), "{what}");
    assert!(what.contains("One founder's practice"), "{what}");
    // One note for the part, at the narrowest place, with the place in its detail.
    assert!(
        f[0].location
            .detail
            .as_deref()
            .is_some_and(|d| !d.is_empty()),
        "{:?}",
        f[0].location
    );
}

#[test]
fn common_parts_need_no_vent() {
    let size = [60.0, 60.0, 40.0];
    let parts = [
        ("a plain block", cut_box(size, &[])),
        (
            "a slot 10 mm wide",
            cut_box(size, &[([25.0, 10.0, 20.0], [35.0, 50.0, 40.0])]),
        ),
        ("a cup", stored("parts/cup.brep.json")),
        // The D3 hole of the boss is drilled after casting, so no sand stands across it.
        ("a boss with a small hole", stored("parts/boss.brep.json")),
        ("a flanged pipe", stored("examples/flanged-pipe.brep.json")),
    ];
    for (name, part) in parts {
        let f = sand(&part, STEAM);
        assert!(f.is_empty(), "{name}: {f:?}");
    }
}

#[test]
fn only_sand_casting_asks_for_a_vent() {
    let part = slotted(4.0);
    for (process, material) in [
        ("gravity-permanent", "bronze"),
        ("gravity-plaster", "aluminium-a356"),
        ("zamak-gravity", "zamak-3"),
        ("injection", "pp"),
    ] {
        let f = found(&part, process, material, STEAM);
        assert!(f.is_empty(), "{process}: {f:?}");
    }
}

#[test]
fn a_vent_note_takes_no_points() {
    let f = sand(&slotted(4.0), STEAM);
    assert_eq!(f.len(), 1);
    let w = mold::score::weights().expect("weights");
    let rating = mold::score::rate(&f, &w);
    assert_eq!(rating.verdict, Verdict::Ready);
    assert_eq!(rating.score, Some(100));
}

/// The plate 100 x 40 x 4 with a block 20 x 20 x 20 on it, from x = `bx`: the feeder stands on
/// the block, and the far end of the plate has no feeder of its own.
fn plate_with_block(bx: f64) -> Brep {
    cut_box(
        [100.0, 40.0, 24.0],
        &[
            ([0.0, 0.0, 4.0], [bx, 40.0, 24.0]),
            ([bx + 20.0, 0.0, 4.0], [100.0, 40.0, 24.0]),
            ([bx, 0.0, 4.0], [bx + 20.0, 10.0, 24.0]),
            ([bx, 30.0, 4.0], [bx + 20.0, 40.0, 24.0]),
        ],
    )
}

/// The plate 40 x 40 x 4 with a block 20 x 20 x 20 at its centre: the feeder on the block
/// reaches every thin place of the plate.
fn plate_with_centre_block() -> Brep {
    cut_box(
        [40.0, 40.0, 24.0],
        &[
            ([0.0, 0.0, 4.0], [10.0, 40.0, 24.0]),
            ([30.0, 0.0, 4.0], [40.0, 40.0, 24.0]),
            ([10.0, 0.0, 4.0], [30.0, 10.0, 24.0]),
            ([10.0, 30.0, 4.0], [30.0, 40.0, 24.0]),
        ],
    )
}

#[test]
fn a_thin_plate_with_no_feeder_asks_for_a_relief_pocket() {
    let f = sand(&plate_with_block(70.0), RELIEF);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(
        f[0].severity,
        Severity::Note,
        "one founder's practice is advice"
    );
    let what = &f[0].what;
    assert!(what.contains("about 4.0 mm"), "{what}");
    assert!(what.contains("no feeder of its own"), "{what}");
    assert!(what.contains("relief pocket"), "{what}");
    assert!(what.contains("One founder's practice"), "{what}");
}

#[test]
fn a_feeder_that_reaches_the_thin_place_needs_no_pocket() {
    let f = sand(&plate_with_centre_block(), RELIEF);
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn common_parts_need_no_relief_pocket() {
    let parts = [
        ("a plain plate", stored("parts/clean.brep.json")),
        ("a solid block", cut_box([60.0, 60.0, 40.0], &[])),
        ("a cup", stored("parts/cup.brep.json")),
    ];
    for (name, part) in parts {
        let f = sand(&part, RELIEF);
        assert!(f.is_empty(), "{name}: {f:?}");
    }
}

#[test]
fn the_relief_note_is_of_sand_and_metal_molds() {
    let part = plate_with_block(70.0);
    for (process, material) in [
        ("gravity-permanent", "aluminium-a356"),
        ("zamak-gravity", "zamak-3"),
    ] {
        let f = found(&part, process, material, RELIEF);
        assert!(!f.is_empty(), "{process}: {f:?}");
    }
    // Plaster is neither a sand nor a metal mold, and injection changes nothing (the issue).
    for (process, material) in [("gravity-plaster", "aluminium-a356"), ("injection", "pp")] {
        let f = found(&part, process, material, RELIEF);
        assert!(f.is_empty(), "{process}: {f:?}");
    }
}

#[test]
fn a_relief_note_takes_no_points() {
    let f = sand(&plate_with_block(70.0), RELIEF);
    assert_eq!(f.len(), 1);
    let w = mold::score::weights().expect("weights");
    let rating = mold::score::rate(&f, &w);
    assert_eq!(rating.verdict, Verdict::Ready);
    assert_eq!(rating.score, Some(100));
}
