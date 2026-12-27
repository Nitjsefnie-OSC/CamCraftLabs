//! The ways to hold name soft jaws only where the placement of **Show jaws** takes them
//! (CamCraftLabs#1294), and the Make it page asks for none that it refuses.
//!
//! - `boss`: a plate 2 mm thick with a boss, so the part is tall enough but its edge is not.
//! - `two_way_bracket`: the same with a rib each way.
//! - `sheet_holes_ok`: two sides that share no length along the jaws.
//! - A disc with four slots in its rim: soft jaws hold it however it is turned in the file.
//! - `no_clamp`, `ring_pad`, `knob`: soft jaws that fit stay in the advice.
//!
//! Provenance: our own tests and our own parts.

mod common;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/slotted.rs"]
mod slotted;
#[path = "common/turned.rs"]
mod turned;

use common::data;
use machinability::brep::Brep;
use machinability::jaws::{self, JawType, Refusal, Sizes};
use machinability::plan::{Hold, Setup};
use machinability::settings::six_axes;
use machinability::worksheet::{Answers, make, words};
use machinability::{Settings, analyze, reader};
use slotted::slotted;
use turned::turn;

fn part(path: &str) -> Brep {
    reader::load(&data(&format!("{path}.brep.json"))).expect("load")
}

fn both_sides() -> Settings {
    Settings {
        directions: six_axes(),
        machine_stock_faces: true,
        ..Settings::default()
    }
}

/// For each setup: whether the advice names soft jaws, and how the placement answers.
fn asked(path: &str, s: &Settings) -> Vec<(bool, Result<f64, Refusal>)> {
    let b = part(path);
    let a = analyze(path, &b, s).expect("analyze");
    let sizes = Sizes::load().expect("sizes");
    let setups = a.setup_plan.iter().enumerate();
    setups
        .map(|(i, p)| {
            let named = a.hold_ways[i].iter().any(|w| w.id == "soft_jaws");
            let later = &a.setup_plan[i + 1..];
            let j = jaws::place(&b, (p, later), JawType::Soft, s, &sizes);
            (named, j.map(|j| j.grip_height))
        })
        .collect()
}

#[test]
fn no_soft_jaws_on_an_edge_lower_than_the_grip() {
    for path in ["../mold/parts/boss", "other-ways/two_way_bracket"] {
        for (named, placed) in asked(path, &Settings::default()) {
            assert!(!named, "{path}");
            match placed {
                Err(Refusal::LowGrip { grip, .. }) => {
                    assert!((grip - 2.0).abs() < 0.01, "{path}: {grip}")
                }
                other => panic!("{path}: {other:?}"),
            }
        }
    }
}

#[test]
fn no_soft_jaws_on_sides_that_share_no_length() {
    let all = asked("parts/sheet_holes_ok", &Settings::default());
    assert!(matches!(all[..], [(false, Err(Refusal::Apart { .. }))]));
}

#[test]
fn soft_jaws_that_fit_stay_in_the_advice() {
    for path in ["parts/no_clamp", "other-ways/ring_pad", "make-it/knob"] {
        let all = asked(path, &both_sides());
        let (named, placed) = all.last().expect("a setup");
        assert!(*named && placed.is_ok(), "{path}: {placed:?}");
    }
}

#[test]
fn the_advice_names_no_soft_jaws_that_the_placement_refuses() {
    let paths = [
        "../mold/parts/rib",
        "../mold/parts/cup",
        "../mold/test-parts/rib_tip_two_way",
        "other-ways/turned_pin",
        "other-ways/hinge_leaf",
        "parts/round_bar",
    ];
    for s in [Settings::default(), both_sides()] {
        for path in paths {
            for (named, placed) in asked(path, &s) {
                assert!(!named || placed.is_ok(), "{path}: {placed:?}");
            }
        }
    }
}

#[test]
fn the_page_stops_where_the_edge_is_too_low_for_soft_jaws() {
    let b = part("../mold/parts/boss");
    let sheet = make("part", &b, &Settings::default(), &Answers::default()).expect("sheet");
    assert!(!sheet.ready);
    let text = words::text(&sheet, true);
    assert!(text.contains("We know no safe way to hold it"), "{text}");
    assert!(text.contains("not enough metal for the jaws"), "{text}");
    assert!(!text.contains("oft jaws"), "{text}");
}

/// The jaws rest on the two corners beside a slot. The rim has more facets than the search for the
/// closing direction pairs, so it missed that direction at some angles and the drawing refused.
#[test]
fn a_disc_with_slots_is_held_at_every_angle() {
    let (s, sizes) = (Settings::default(), Sizes::load().expect("sizes"));
    let up = Setup {
        side: "top".into(),
        direction: [0.0, 0.0, 1.0],
        faces: vec![],
        hold: Hold::None,
    };
    let disc = slotted([20.0, 20.0], 8.0, 7.0, 0.0);
    // Without the slot of 8 mm, between the ends of the two arcs beside it.
    let long = 2.0 * (20.0_f64.powi(2) - 4.0_f64.powi(2)).sqrt() - 8.0;
    for deg in [0.0, 17.0, 20.0, 33.0, 45.0, 90.0] {
        let b = turn(&disc, deg);
        let j = jaws::place(&b, (&up, &[]), JawType::Soft, &s, &sizes);
        let j = j.unwrap_or_else(|e| panic!("{deg}: {e:?}"));
        assert!(
            (j.grip_height - 12.0).abs() < 1e-6,
            "{deg}: {}",
            j.grip_height
        );
        assert!(
            (j.grip_length - long).abs() < 0.51,
            "{deg}: {}",
            j.grip_length
        );
        assert!(jaws::overlap(&b, &j).is_none(), "{deg}");
    }
}
