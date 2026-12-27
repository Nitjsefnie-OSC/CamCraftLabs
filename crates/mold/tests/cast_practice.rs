//! What a foundry teaches (CamCraftLabs#1406): the core that floats, the way of the feed, the lug
//! on a wall and the inside face of a metal mold. Each has a made-up part where it must speak, and
//! a common part where it must be silent.
//! Provenance: our own test parts; the lift by hand is volume x (metal less sand).

mod common;
#[path = "support/cut_box.rs"]
mod cut_box;
#[allow(dead_code)]
#[path = "support/ribbed_plate.rs"]
mod ribbed_plate;

use cut_box::{P, cut_box};
use findings::{Finding, Severity};
use machinability::brep::Brep;
use machinability::reader;
use mold::Settings;

const UP: P = [0.0, 0.0, 1.0];
const FLOAT: &str = "CAST-CORE-FLOAT";

fn found(part: &Brep, process: &str, material: &str, pull: P, rule: &str) -> Vec<Finding> {
    let s = Settings {
        process: process.into(),
        material: material.into(),
        pull,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    let all = c.report.findings.into_iter();
    all.filter(|f| f.rule_id == rule).collect()
}

fn floats(part: &Brep, pull: P) -> Vec<Finding> {
    found(part, "gravity-sand", "bronze", pull, FLOAT)
}

fn stored(path: &str) -> Brep {
    reader::load(&common::data(path)).expect("a stored part")
}

/// The lift in grams that a finding gives.
fn lift(f: &Finding) -> f64 {
    let words: Vec<&str> = f.what.split(' ').collect();
    let at = words.iter().position(|w| *w == "g,").expect("grams");
    words[at - 1].parse().expect("a number")
}

/// A block 60 x 60 x 40 with a hollow 30 x 20 from the side, `deep` mm in.
fn block(deep: f64) -> Brep {
    cut_box(
        [60.0, 60.0, 40.0],
        &[([0.0, 15.0, 10.0], [deep, 45.0, 30.0])],
    )
}

/// The lift of 1 cm3 of sand in bronze: 0.266 lb/in3 of metal less 105 lb/ft3 of sand.
fn grams_per_cm3() -> f64 {
    (0.266 - 105.0 / 1728.0) * 453.592_37 / 16.387_064
}

#[test]
fn a_long_core_with_a_free_end_costs_and_its_lift_is_the_one_by_hand() {
    let f = floats(&block(50.0), UP);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].severity, Severity::Costly);
    assert!(f[0].what.contains("held at one end only"), "{}", f[0].what);
    // 30 x 20 x 50 mm is 30 cm3.
    let want = 30.0 * grams_per_cm3();
    let got = lift(&f[0]);
    assert!(
        (got - want).abs() < 0.05 * want,
        "{got} g, by hand {want} g"
    );
}

#[test]
fn a_core_held_at_both_ends_and_a_shallow_one_are_only_a_note() {
    for (deep, held) in [(60.0, "held at 2 openings"), (15.0, "one end only")] {
        let f = floats(&block(deep), UP);
        assert_eq!(f.len(), 1, "{deep}: {f:?}");
        assert_eq!(f[0].severity, Severity::Note, "{deep}");
        assert!(f[0].what.contains(held), "{}", f[0].what);
    }
}

#[test]
fn a_closed_hollow_has_nothing_that_holds_its_core() {
    let hollow = ([10.0, 15.0, 10.0], [50.0, 45.0, 30.0]);
    let f = floats(&cut_box([60.0, 60.0, 40.0], &[hollow]), UP);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].severity, Severity::Costly);
    assert!(f[0].what.contains("no opening"), "{}", f[0].what);
}

#[test]
fn common_parts_need_no_core() {
    // A pocket and a hole along the pull are filled by the mold itself; the sand between two
    // flanges is a part of the mold; a small cross hole is drilled.
    let size = [60.0, 60.0, 40.0];
    let parts = [
        ("plain", cut_box(size, &[])),
        ("pocket", cut_box(size, &[([10.0; 3], [50.0, 50.0, 40.0])])),
        (
            "hole along the pull",
            cut_box(size, &[([15.0, 15.0, 0.0], [45.0, 45.0, 40.0])]),
        ),
        (
            "groove in the side",
            cut_box(size, &[([0.0, 0.0, 10.0], [20.0, 60.0, 30.0])]),
        ),
        (
            "small cross hole",
            cut_box(size, &[([0.0, 28.0, 18.0], [60.0, 32.0, 22.0])]),
        ),
        ("cup", stored("parts/cup.brep.json")),
        ("flanged pipe", stored("examples/flanged-pipe.brep.json")),
    ];
    for (name, part) in parts {
        let f = floats(&part, UP);
        assert!(f.is_empty(), "{name}: {f:?}");
    }
}

#[test]
fn only_sand_casting_speaks_of_a_floating_core() {
    let part = block(50.0);
    for (process, material) in [
        ("gravity-permanent", "bronze"),
        ("gravity-plaster", "aluminium-a356"),
        ("zamak-gravity", "zamak-3"),
        ("injection", "pp"),
    ] {
        let f = found(&part, process, material, UP, FLOAT);
        assert!(f.is_empty(), "{process}: {f:?}");
    }
}

/// A plate 100 x 40 x 4 on a web 6 thick, with a block 40 x 40 x 20 at the foot of the web.
fn hidden_block() -> Brep {
    cut_box(
        [100.0, 40.0, 60.0],
        &[
            ([0.0, 0.0, 0.0], [30.0, 40.0, 56.0]),
            ([70.0, 0.0, 0.0], [100.0, 40.0, 56.0]),
            ([30.0, 0.0, 20.0], [47.0, 40.0, 56.0]),
            ([53.0, 0.0, 20.0], [70.0, 40.0, 56.0]),
        ],
    )
}

fn unfed(part: &Brep) -> Vec<Finding> {
    let all = found(part, "gravity-sand", "aluminium-a356", UP, "CAST-RISER");
    let no_riser = |f: &Finding| f.severity == Severity::Costly;
    all.into_iter().filter(no_riser).collect()
}

#[test]
fn a_thick_block_behind_a_thin_web_names_the_narrow_place() {
    let f = unfed(&hidden_block());
    assert!(!f.is_empty());
    for f in &f {
        let why = &f.why.text;
        assert!(why.contains("freezes first and cuts"), "{why}");
        let mm = neck(f).expect("a thickness");
        assert!((mm - 6.0).abs() <= 0.1, "the web is 6 mm: {why}");
    }
}

/// A plate on a web of the same thickness, with a square block along the foot of the web.
fn plate_on_web(size: P, web: f64, block: f64) -> Brep {
    let [x, y, z] = size;
    let top = z - web;
    let (w0, w1) = ((x - web) / 2.0, (x + web) / 2.0);
    let (b0, b1) = ((x - block) / 2.0, (x + block) / 2.0);
    cut_box(
        size,
        &[
            ([0.0, 0.0, 0.0], [b0, y, top]),
            ([b1, 0.0, 0.0], [x, y, top]),
            ([b0, 0.0, block], [w0, y, top]),
            ([w1, 0.0, block], [b1, y, top]),
        ],
    )
}

/// The narrowest place that the finding names, in mm.
fn neck(f: &Finding) -> Option<f64> {
    let mm = f.why.text.split("narrows to about ").nth(1)?;
    Some(mm.split(' ').next()?.parse().expect("a number"))
}

#[test]
fn a_thin_web_is_measured_right_or_not_spoken_of() {
    let (mut with_finding, mut measured) = (0, 0);
    // The parts of the reviews, and small ones whose web the voxels do resolve.
    for (size, web, block) in [
        ([200.0, 120.0, 120.0], 3.0, 7.5),
        ([300.0, 200.0, 150.0], 5.0, 12.0),
        ([400.0, 160.0, 240.0], 4.0, 12.0),
        ([400.0, 160.0, 240.0], 5.0, 15.0),
        ([300.0, 120.0, 180.0], 4.0, 15.0),
        ([500.0, 300.0, 200.0], 4.0, 16.0),
        ([600.0, 400.0, 34.0], 4.0, 12.0),
        ([100.0, 40.0, 60.0], 5.0, 15.0),
        ([100.0, 60.0, 60.0], 8.0, 20.0),
        ([150.0, 80.0, 80.0], 8.0, 24.0),
    ] {
        let found = unfed(&plate_on_web(size, web, block));
        with_finding += usize::from(!found.is_empty());
        for f in &found {
            let why = &f.why.text;
            assert!(!why.contains("never gets thinner"), "{size:?}: {why}");
            if let Some(mm) = neck(f) {
                measured += 1;
                assert!((mm - web).abs() <= 0.1, "{size:?}, web {web}: {why}");
            }
        }
    }
    assert!(with_finding >= 8, "{with_finding} parts have a finding");
    assert!(measured > 0, "no part gave a narrowest place");
}

#[test]
fn a_boss_with_a_free_top_is_not_said_to_be_cut_off() {
    for part in ["parts/boss.brep.json", "parts/thick.brep.json"] {
        for f in unfed(&stored(part)) {
            assert!(!f.why.text.contains("cuts the thick"), "{}", f.why.text);
        }
    }
}

#[test]
fn each_of_two_bosses_gets_a_riser_on_its_own_free_top() {
    // CamCraftLabs#1424: the tops are free, so no finding says that no riser can stand there.
    for (part, apart) in [("boss_pair_far", 6.0), ("boss_pair_near", 1.0)] {
        let brep = stored(&format!("test-parts/{part}.brep.json"));
        let f = unfed(&brep);
        assert!(f.is_empty(), "{part}: {f:?}");
        let notes = found(&brep, "gravity-sand", "aluminium-a356", UP, "CAST-RISER");
        assert_eq!(notes.len(), 2, "{part}: {notes:?}");
        let s = Settings {
            process: "gravity-sand".into(),
            material: "aluminium-a356".into(),
            pull: UP,
            ..Settings::default()
        };
        let facts = mold::check(part, &brep, &s).expect("check").cast;
        let facts = facts.expect("the facts of a casting");
        assert!(facts.unfed.is_empty(), "{part}: {:?}", facts.unfed);
        let at: Vec<P> = facts.feeders.iter().map(|f| f.at).collect();
        assert_eq!(at.len(), 2, "{part}: {at:?}");
        assert!((at[0][1] - at[1][1]).abs() > apart, "{part}: {at:?}");
        for f in &facts.feeders {
            assert!(!f.faces.is_empty(), "{part}: mold make stands a riser");
        }
    }
}

/// `part` turned by `deg` about the pull.
fn turned(mut part: Brep, deg: f64) -> Brep {
    let (s, c) = deg.to_radians().sin_cos();
    for v in part.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        *v = [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]];
    }
    part
}

#[test]
fn a_web_is_told_however_the_part_is_turned() {
    // CamCraftLabs#1424, point 2: at 45 degrees the box round the part is the largest.
    for deg in [0.0, 20.0, 45.0, 70.0] {
        let f = unfed(&turned(plate_on_web([120.0, 80.0, 60.0], 6.0, 18.0), deg));
        assert!(!f.is_empty(), "{deg}");
        for f in &f {
            let why = &f.why.text;
            let mm = neck(f).unwrap_or_else(|| panic!("{deg}: no narrow place: {why}"));
            assert!((mm - 6.0).abs() <= 0.1, "{deg}: {why}");
        }
    }
}

#[test]
fn a_lug_on_a_wall_is_told_of_the_dimple_and_a_thin_rib_is_not() {
    // Outlines in X and Z: a wall 4 mm thick with a rib, and an angle.
    let tee = |rib: f64| {
        let t = rib / 2.0;
        let q = [
            [-30.0, 0.0],
            [30.0, 0.0],
            [30.0, 4.0],
            [t, 4.0],
            [t, 20.0],
            [-t, 20.0],
            [-t, 4.0],
            [-30.0, 4.0],
        ];
        ribbed_plate::prism(&q.map(|p| (p, 0.0)), 60.0)
    };
    let of = |part: &Brep| found(part, "zamak-gravity", "zamak-3", UP, "CAST-JUNCTION");
    let f = of(&tee(4.0));
    assert_eq!(f.len(), 1);
    let why = &f[0].why.text;
    // One founder's practice: the text says so, with the place in the video.
    assert!(why.contains("one founder's plate"), "{why}");
    assert!(why.contains("metal mold"), "{why}");
    let sources = f[0].why.source.document.as_deref().unwrap_or("");
    assert!(
        sources.contains("https://youtu.be/KUJDB1jnomg?t=437"),
        "{sources}"
    );
    assert!(of(&tee(2.4)).is_empty());
}

#[test]
fn only_the_inside_faces_of_a_metal_mold_are_said_to_be_gripped() {
    let part = stored("parts/draft.brep.json");
    let f = found(
        &part,
        "gravity-permanent",
        "aluminium-a356",
        UP,
        "CAST-DRAFT",
    );
    assert!(f.iter().any(|f| f.what.contains("inside (core)")));
    assert!(f.iter().any(|f| f.what.contains("outside (cavity)")));
    for f in &f {
        let inside = f.what.contains("inside (core)");
        assert_eq!(f.why.text.contains("grips the mold"), inside, "{}", f.what);
    }
    let sand = found(
        &part,
        "gravity-sand",
        "aluminium-a356",
        UP,
        "CAST-DRAFT-SAND",
    );
    assert!(!sand.is_empty());
    assert!(sand.iter().all(|f| !f.why.text.contains("grips")));
}
