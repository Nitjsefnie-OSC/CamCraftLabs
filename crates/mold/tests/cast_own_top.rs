//! A thick section with a free top of its own, and the way of the feed on a turned part
//! (CamCraftLabs#1424).
//! Provenance: our own test parts.

mod common;
#[allow(dead_code)]
#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, UP, cut_box};
use findings::{Finding, Severity};
use machinability::brep::Brep;
use machinability::reader;
use mold::make::{MakeSettings, make};
use mold::{Check, Settings};

fn checked(part: &Brep) -> Check {
    let s = Settings {
        process: "gravity-sand".into(),
        material: "aluminium-a356".into(),
        pull: UP,
        ..Settings::default()
    };
    mold::check("part", part, &s).expect("check")
}

fn risers(c: &Check, severity: Severity) -> Vec<&Finding> {
    let all = c.report.findings.iter();
    all.filter(|f| f.rule_id == "CAST-RISER" && f.severity == severity)
        .collect()
}

/// The part turned about Z by some degrees.
fn turned(mut part: Brep, degrees: f64) -> Brep {
    let (s, c) = degrees.to_radians().sin_cos();
    for p in part.faces.iter_mut().flat_map(|f| &mut f.vertices) {
        *p = [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
    }
    part
}

#[test]
fn each_of_two_bosses_has_a_feeder_on_its_own_free_top() {
    for name in ["boss_pair_far", "boss_pair_near"] {
        let path = common::data(&format!("test-parts/{name}.brep.json"));
        let c = checked(&reader::load(&path).expect("a stored part"));
        let costly = risers(&c, Severity::Costly);
        assert!(costly.is_empty(), "{name}: {costly:?}");
        assert_eq!(risers(&c, Severity::Note).len(), 2, "{name}");
        let cast = c.cast.expect("the casting facts");
        assert!(cast.unfed.is_empty(), "{name}: {:?}", cast.unfed);
        let at: Vec<P> = cast.feeders.iter().map(|f| f.at).collect();
        assert_eq!(at.len(), 2, "{name}: {at:?}");
        // On the tops, 10 mm over the plate of 2, and not both on one boss of 8 mm.
        assert!(at.iter().all(|p| (p[2] - 12.0).abs() < 0.01), "{at:?}");
        let apart = (at[0][0] - at[1][0]).hypot(at[0][1] - at[1][1]);
        assert!(apart > 8.0, "{name}: {at:?}");
    }
}

#[test]
fn the_gravity_mold_of_two_bosses_has_a_riser_on_each() {
    let process = "gravity-permanent";
    let s = MakeSettings {
        cavities: 1,
        check: Settings {
            process: process.into(),
            material: "aluminium-a356".into(),
            ..Settings::default()
        },
        process: process.into(),
        mold_material: None,
        machine: String::new(),
        crucible: None,
        crucible_cm3: None,
        add_draft: false,
        shrink_pct: None,
        part_body: "part".into(),
        gate_at: None,
        cosmetic_faces: Vec::new(),
        gate: Default::default(),
        open_mold: false,
    };
    let path = common::data("test-parts/boss_pair_far.brep.json");
    let part = reader::load(&path).expect("a stored part");
    let made = make("part", &part, &s).expect("a mold");
    let risers = made.plan.cuts.iter().filter(|c| c.rule == "CAST-RISER");
    assert_eq!(risers.count(), 2);
}

#[test]
fn no_two_feeders_stand_on_one_place_of_a_ridge() {
    // A plate 60 x 60 x 3 with a ridge 9 wide and 14 high across it: two sides, one top.
    let part = cut_box(
        [60.0, 60.0, 17.0],
        &[
            ([0.0, 0.0, 3.0], [25.5, 60.0, 17.0]),
            ([34.5, 0.0, 3.0], [60.0, 60.0, 17.0]),
        ],
    );
    let c = checked(&part);
    let costly = risers(&c, Severity::Costly);
    assert!(costly.is_empty(), "{costly:?}");
    let feeders = c.cast.expect("the casting facts").feeders;
    let at: Vec<P> = feeders.iter().map(|f| f.at).collect();
    assert!(!at.is_empty());
    for (i, a) in at.iter().enumerate() {
        for b in &at[..i] {
            assert!((a[0] - b[0]).hypot(a[1] - b[1]) > 8.0, "{at:?}");
        }
    }
}

/// A plate on a web of the same thickness, with a square block along the foot of the web.
fn plate_on_web([x, y, z]: P, web: f64, block: f64) -> Brep {
    let top = z - web;
    let (w0, w1) = ((x - web) / 2.0, (x + web) / 2.0);
    let (b0, b1) = ((x - block) / 2.0, (x + block) / 2.0);
    cut_box(
        [x, y, z],
        &[
            ([0.0, 0.0, 0.0], [b0, y, top]),
            ([b1, 0.0, 0.0], [x, y, top]),
            ([b0, 0.0, block], [w0, y, top]),
            ([w1, 0.0, block], [b1, y, top]),
        ],
    )
}

/// How many findings name `web` as the narrowest place, and how many there are. None names
/// another thickness or says that the way never gets thinner.
fn told(part: &Brep, web: f64, name: &str) -> (usize, usize) {
    let c = checked(part);
    let all = risers(&c, Severity::Costly);
    let mut named = 0;
    for f in &all {
        let why = &f.why.text;
        assert!(!why.contains("never gets thinner"), "{name}: {why}");
        if let Some(rest) = why.split("narrows to about ").nth(1) {
            let mm: f64 = rest.split(' ').next().expect("mm").parse().expect("mm");
            assert!((mm - web).abs() <= 0.1, "{name}: {why}");
            named += 1;
        }
    }
    (named, all.len())
}

#[test]
fn the_way_is_told_however_the_part_is_turned_about_the_pull() {
    let part = plate_on_web([120.0, 80.0, 60.0], 6.0, 18.0);
    for degrees in [0.0, 7.0, 20.0, 45.0, 71.0, 90.0, 135.0] {
        let name = format!("{degrees} degrees");
        let (named, all) = told(&turned(part.clone(), degrees), 6.0, &name);
        assert!(all > 0, "{name}: no finding");
        assert_eq!(named, all, "{name}: the way is not told");
    }
}

#[test]
fn the_way_through_the_web_of_a_larger_part_is_told() {
    for (size, web, block) in [
        ([200.0, 120.0, 90.0], 6.0, 18.0),
        ([300.0, 200.0, 150.0], 10.0, 30.0),
    ] {
        for degrees in [0.0, 45.0] {
            let name = format!("{size:?}, web {web}, {degrees} degrees");
            let part = turned(plate_on_web(size, web, block), degrees);
            let (named, all) = told(&part, web, &name);
            assert!(all > 0 && named == all, "{name}: {named} of {all}");
        }
    }
}
