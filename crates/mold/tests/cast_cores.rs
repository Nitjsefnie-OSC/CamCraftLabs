//! The sand core that floats (CamCraftLabs#1406) in castings whose channels bend and branch: the
//! volume, the openings and the severity are those by hand, however the part is turned about the
//! pull. Provenance: our own test parts; the lift is volume x (metal less sand).

#[allow(dead_code)]
#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, cut_box};
use findings::{Finding, Severity};
use machinability::brep::Brep;
use mold::Settings;

const COSTLY: Severity = Severity::Costly;
const NOTE: Severity = Severity::Note;

/// The part turned about Z by some degrees.
fn turned(mut part: Brep, degrees: f64) -> Brep {
    let (s, c) = degrees.to_radians().sin_cos();
    for p in part.faces.iter_mut().flat_map(|f| &mut f.vertices) {
        *p = [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
    }
    part
}

fn floats(part: &Brep) -> Vec<Finding> {
    let s = Settings {
        process: "gravity-sand".into(),
        material: "bronze".into(),
        pull: [0.0, 0.0, 1.0],
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    let all = c.report.findings.into_iter();
    all.filter(|f| f.rule_id == "CAST-CORE-FLOAT").collect()
}

/// The lift in grams that a finding gives.
fn lift(f: &Finding) -> f64 {
    let words: Vec<&str> = f.what.split(' ').collect();
    let at = words.iter().position(|w| *w == "g,").expect("grams");
    words[at - 1].parse().expect("a number")
}

/// The lift of 1 cm3 of sand in bronze: 0.266 lb/in3 of metal less 105 lb/ft3 of sand.
fn grams_per_cm3() -> f64 {
    (0.266 - 105.0 / 1728.0) * 453.592_37 / 16.387_064
}

/// One core of `cm3`, held as `held` says, whichever way the part is turned.
fn one_core(size: P, cuts: &[(P, P)], cm3: f64, held: &str, severity: Severity) {
    for degrees in [0.0, 20.0, 45.0] {
        let f = floats(&turned(cut_box(size, cuts), degrees));
        assert_eq!(f.len(), 1, "{degrees} deg: {f:?}");
        let what = &f[0].what;
        assert!(what.ends_with(held), "{degrees} deg: {what}");
        assert_eq!(f[0].severity, severity, "{degrees} deg: {what}");
        let want = cm3 * grams_per_cm3();
        assert!(
            (lift(&f[0]) - want).abs() < 0.04 * want,
            "{degrees} deg: by hand {want} g: {what}"
        );
    }
}

fn no_core(size: P, cuts: &[(P, P)]) {
    for degrees in [0.0, 20.0, 45.0] {
        let f = floats(&turned(cut_box(size, cuts), degrees));
        assert!(f.is_empty(), "{degrees} deg: {f:?}");
    }
}

/// A channel 20 mm high, 10 mm over the floor, from (x0, y0) to (x1, y1).
fn flat(x0: f64, y0: f64, x1: f64, y1: f64) -> (P, P) {
    ([x0, y0, 10.0], [x1, y1, 30.0])
}

const BLOCK: P = [80.0, 80.0, 40.0];

#[test]
fn an_elbow_is_one_core() {
    let cuts = [flat(0.0, 30.0, 50.0, 50.0), flat(30.0, 0.0, 50.0, 50.0)];
    one_core(BLOCK, &cuts, 32.0, "held at 2 openings", NOTE);
}

#[test]
fn a_tee_is_one_core() {
    let cuts = [flat(0.0, 30.0, 80.0, 50.0), flat(30.0, 0.0, 50.0, 50.0)];
    one_core(BLOCK, &cuts, 44.0, "held at 3 openings", NOTE);
}

#[test]
fn a_cross_is_one_core() {
    let cuts = [flat(0.0, 30.0, 80.0, 50.0), flat(30.0, 0.0, 50.0, 80.0)];
    one_core(BLOCK, &cuts, 56.0, "held at 4 openings", NOTE);
}

#[test]
fn a_tee_with_a_closed_end_is_one_core() {
    let cuts = [flat(80.0, 0.0, 100.0, 80.0), flat(20.0, 30.0, 100.0, 50.0)];
    let size = [120.0, 80.0, 40.0];
    one_core(size, &cuts, 56.0, "held at 2 openings", NOTE);
}

#[test]
fn a_chamber_with_windows_in_two_walls_has_two_openings() {
    let cuts = [
        flat(20.0, 20.0, 80.0, 80.0),
        flat(80.0, 40.0, 100.0, 60.0),
        flat(40.0, 80.0, 60.0, 100.0),
    ];
    let size = [100.0, 100.0, 40.0];
    one_core(size, &cuts, 88.0, "held at 2 openings", NOTE);
}

#[test]
fn two_windows_in_one_wall_do_not_hold_the_far_end() {
    let cuts = [
        flat(20.0, 20.0, 80.0, 80.0),
        flat(80.0, 25.0, 100.0, 40.0),
        flat(80.0, 60.0, 100.0, 75.0),
    ];
    let held = "held at 2 openings, all on the same side";
    one_core([100.0, 100.0, 40.0], &cuts, 84.0, held, COSTLY);
}

#[test]
fn a_hole_from_above_joins_the_channel_under_it() {
    // As wide as the channel, so that its foot has no metal above and none along the channel.
    let hole = ([30.0, 30.0, 10.0], [50.0, 50.0, 40.0]);
    let cuts = [flat(0.0, 30.0, 80.0, 50.0), hole];
    one_core(BLOCK, &cuts, 36.0, "held at 3 openings", NOTE);
}

#[test]
fn a_through_hole_along_the_pull_does_not_hide_the_channel_across_it() {
    let hole = ([20.0, 20.0, 0.0], [40.0, 40.0, 40.0]);
    let cuts = [flat(0.0, 20.0, 60.0, 40.0), hole];
    one_core([60.0, 60.0, 40.0], &cuts, 32.0, "held at 4 openings", NOTE);
    // A wide pocket with a groove in one wall is filled by the mold.
    let pocket = ([10.0, 10.0, 5.0], [70.0, 70.0, 40.0]);
    no_core(BLOCK, &[pocket, flat(5.0, 10.0, 10.0, 70.0)]);
}

#[test]
fn a_narrow_hole_is_drilled_and_needs_no_core() {
    let size = [60.0, 60.0, 40.0];
    for wide in [8.0, 10.0, 12.0] {
        let (a, b) = (30.0 - wide / 2.0, 30.0 + wide / 2.0);
        let z = (20.0 - wide / 2.0, 20.0 + wide / 2.0);
        no_core(size, &[([0.0, a, z.0], [45.0, b, z.1])]);
    }
    no_core(size, &[([0.0, 27.0, 17.0], [60.0, 33.0, 23.0])]);
}

#[test]
fn a_thin_core_in_a_large_part_is_measured_at_each_height() {
    for z in [20.0, 23.0] {
        let core = ([0.0, 50.0, z], [250.0, 250.0, z + 3.0]);
        let size = [300.0, 300.0, 60.0];
        one_core(size, &[core], 150.0, "held at one end only", COSTLY);
    }
}

#[test]
fn a_space_open_all_round_is_a_part_of_the_mold() {
    // Two plates on four posts, on one wall, and on an angle of two walls.
    let posts = [
        ([10.0, 0.0, 10.0], [70.0, 80.0, 30.0]),
        ([0.0, 10.0, 10.0], [80.0, 70.0, 30.0]),
    ];
    no_core(BLOCK, &posts);
    no_core(BLOCK, &[flat(0.0, 0.0, 80.0, 30.0)]);
    no_core(BLOCK, &[flat(0.0, 0.0, 70.0, 70.0)]);
}
