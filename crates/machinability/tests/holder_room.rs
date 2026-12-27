//! Room for the tool holder beside a high wall (CamCraftLabs#1294): the hint speaks for a hole and
//! for a corner at the foot of a wall that is higher than the tool sticks out, stays silent on
//! common parts, and changes no finding and no score.
//! Provenance: our own tests and our own test parts.

mod common;
#[path = "common/drilled.rs"]
mod drilled;
#[path = "common/housing.rs"]
mod housing;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use common::data;
use drilled::{Cut, flat, strips};
use housing::housing;
use machinability::brep::Brep;
use machinability::text::with_language;
use machinability::{Settings, analyze, reader};
use shapes::block;

fn hint(b: &Brep, s: &Settings) -> Option<String> {
    let a = analyze("part", b, s).expect("analyze");
    let mut all = a.setup_hints.iter().flatten();
    let found = all.find(|h| h.id == "holder_room");
    found.map(|h| h.text.clone())
}

fn told(b: &Brep) -> Option<String> {
    hint(b, &Settings::default())
}

/// A foot 12 high with a hole of 5 mm, `far` mm from the wall that stands `tall` high beside it.
fn angle(far: f64, tall: f64) -> Brep {
    let foot = flat([0.0, 40.0], 12.0, Cut::Hole([40.0 - far, 0.0], 5.0));
    strips(&[foot, flat([40.0, 60.0], tall, Cut::None)], 50.0)
}

/// `a` and `b` in one file, `b` moved by `by`.
fn both(mut a: Brep, b: Brep, by: [f64; 3]) -> Brep {
    let n = a.faces.len();
    let to = |v: [f64; 3]| [v[0] + by[0], v[1] + by[1], v[2] + by[2]];
    for mut f in b.faces {
        f.id += n;
        f.vertices = f.vertices.into_iter().map(to).collect();
        f.origin = f.origin.map(to);
        a.faces.push(f);
    }
    for mut e in b.edges {
        e.faces = e.faces.iter().map(|f| f + n).collect();
        (e.a, e.b, e.mid) = (to(e.a), to(e.b), to(e.mid));
        a.edges.push(e);
    }
    a.volume += b.volume;
    a
}

/// The pocket of `housing` (8 deep, corners of 3 mm), with a wall `tall` high on the rim, `far` mm
/// from the pocket.
fn walled(far: f64, tall: f64) -> Brep {
    let wall = strips(&[flat([0.0, 8.0 - far], tall, Cut::None)], 50.0);
    both(housing(&[[3.0; 4]]), wall, [20.0 + far, 0.0, 20.0])
}

#[test]
fn a_hole_at_the_foot_of_a_high_wall_hears_of_the_holder() {
    let b = angle(6.0, 80.0);
    let text = told(&b).expect("the hint");
    assert!(
        text.contains("this 5.0 mm hole is high. A holder more than 12.0 mm across hits it when the drill sticks out 50.0 mm."),
        "{text}"
    );
    assert!(
        text.contains("there nothing of the part is beside the holder"),
        "{text}"
    );
    assert!(
        text.contains("under 20 mm of room, our own limit"),
        "{text}"
    );
    // Turned about the tool it is the same part.
    assert_eq!(told(&turned::turn(&b, 30.0)), Some(text));
}

/// The hole of `angle` 6 mm from the upper wall, with a wall below it `far` mm from its axis.
fn between(far: f64) -> Brep {
    let lower = strips(&[flat([34.0 + far, 60.0], 80.0, Cut::None)], 50.0);
    both(angle(6.0, 80.0), lower, [0.0, 0.0, -80.0])
}

#[test]
fn the_other_side_gives_its_room_and_not_that_the_holder_fits() {
    // A holder of 30 mm hits both walls: the hint says how much room there is.
    let text = told(&between(11.0)).expect("the hint");
    assert!(
        text.contains("From the other side a holder up to 22.0 mm across has room"),
        "{text}"
    );
    assert!(text.contains("if your holder is no larger"), "{text}");
    // As little room as here: no word of the other side.
    let text = told(&between(9.0)).expect("the hint");
    assert!(!text.contains("other side"), "{text}");
}

/// A strip along Y from X `x[0]` to `x[1]` and from Z `z[0]` to `z[1]`, beside `b`.
fn with_arm(b: Brep, x: [f64; 2], z: [f64; 2]) -> Brep {
    let arm = strips(&[flat([0.0, x[1] - x[0]], z[1] - z[0], Cut::None)], 50.0);
    both(b, arm, [x[0], 0.0, z[0]])
}

#[test]
fn a_drill_that_would_hit_the_part_is_not_sent_there() {
    // The axis of the 5 mm hole is at X 34: an arm 20 mm under the foot covers a part of the hole.
    for off in [0.5, 1.0, 2.0] {
        let b = with_arm(angle(6.0, 80.0), [34.0 + off, 60.0], [-30.0, -20.0]);
        let text = told(&b).expect("the hint");
        assert!(!text.contains("other side"), "{off}: {text}");
        assert!(
            text.contains("Use a longer drill or a slim holder"),
            "{text}"
        );
    }
    let b = with_arm(angle(6.0, 80.0), [36.6, 60.0], [-30.0, -20.0]);
    let text = told(&b).expect("the hint");
    assert!(text.contains("Drill it from the other side"), "{text}");
    // An arm over the hole: no drill comes from there, so no word of its holder.
    let b = with_arm(angle(6.0, 80.0), [35.0, 40.0], [30.0, 40.0]);
    assert_eq!(told(&b), None);
}

#[test]
fn a_low_or_far_wall_leaves_the_holder_room() {
    // The drill sticks out 50 mm from the underside.
    assert!(told(&angle(6.0, 51.0)).is_some());
    assert_eq!(told(&angle(6.0, 50.0)), None);
    assert!(told(&angle(9.9, 80.0)).is_some());
    assert_eq!(told(&angle(10.0, 80.0)), None);
}

#[test]
fn a_pocket_beside_a_high_wall_hears_of_the_holder() {
    // The axis of the corner is 3 mm from the wall of the pocket, and 5 mm from the high wall.
    let text = told(&walled(2.0, 40.0)).expect("the hint");
    assert!(
        text.contains("this corner takes a tool of up to 6.0 mm"),
        "{text}"
    );
    assert!(
        text.contains("more than 10.0 mm across hits it when the tool sticks out 24.0 mm"),
        "{text}"
    );
    assert!(text.contains("Use a slim holder"), "{text}");
    // The pocket is 8 deep: a wall up to 16 over its rim is no higher than the tool sticks out.
    assert_eq!(told(&walled(2.0, 16.0)), None);
    assert!(told(&walled(2.0, 17.0)).is_some());
    assert_eq!(told(&walled(7.0, 40.0)), None);
}

#[test]
fn a_longer_tool_in_the_settings_is_heard() {
    let long = Settings {
        max_depth_ratio: 10.0,
        ..Settings::default()
    };
    assert_eq!(hint(&walled(2.0, 40.0), &long), None);
}

#[test]
fn the_hint_costs_no_points() {
    let near = analyze("part", &angle(9.9, 80.0), &Settings::default()).expect("analyze");
    let far = analyze("part", &angle(10.1, 80.0), &Settings::default()).expect("analyze");
    assert_eq!(near.score, far.score);
    assert_eq!(near.report.findings.len(), far.report.findings.len());
}

#[test]
fn common_parts_stay_silent() {
    assert_eq!(told(&block(120.0, 80.0, 26.0, 8.0)), None);
    assert_eq!(told(&housing(&[[3.0; 4], [3.0; 4]])), None);
    for name in ["plain_block", "clean", "thin_wall", "round_bar"] {
        let b = reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load");
        assert_eq!(told(&b), None, "{name}");
    }
}

#[test]
fn every_language_keeps_the_sizes() {
    let (hole, corner) = (angle(6.0, 80.0), walled(2.0, 40.0));
    let two = between(11.0);
    for tag in machinability::text::CATALOGS.others.iter().map(|o| o.0) {
        for (b, sizes) in [
            (&hole, ["5.0 mm", "12.0 mm", "50.0 mm", "20 mm"]),
            (&two, ["5.0 mm", "12.0 mm", "22.0 mm", "20 mm"]),
            (&corner, ["6.0 mm", "10.0 mm", "24.0 mm", "20 mm"]),
        ] {
            let text = with_language(tag, || told(b)).expect("the hint");
            for size in sizes {
                assert!(text.contains(size), "{tag}: {text}");
            }
        }
    }
}
