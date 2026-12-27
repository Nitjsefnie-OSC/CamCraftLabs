//! A little less height, and the next thinner plate is enough (CamCraftLabs#1294): the hint speaks
//! on a flat part that is only just thicker than a plate that dealers have, stays silent on a common
//! one, and changes no finding and no score.
//! Provenance: our own tests and our own test parts.

mod common;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use common::data;
use machinability::brep::Brep;
use machinability::text::with_language;
use machinability::{Settings, analyze, reader};
use shapes::{block, disc};

fn hint(b: &Brep, s: &Settings) -> Option<String> {
    let a = analyze("part", b, s).expect("analyze");
    let mut all = a.setup_hints.iter().flatten();
    let found = all.find(|h| h.id == "thinner_plate");
    found.map(|h| h.text.clone())
}

fn of(material: &str) -> Settings {
    Settings {
        material: material.into(),
        ..Settings::default()
    }
}

#[test]
fn a_part_just_over_a_plate_hears_of_the_thinner_one() {
    let b = block(120.0, 80.0, 26.0, 8.0);
    let text = hint(&b, &Settings::default()).expect("the hint");
    assert_eq!(
        text,
        "This part is 26 mm thick. At 25 mm or less, 25 mm plate is enough; now it takes 30 mm \
         plate. At 25.4 mm or less, 1 in plate is enough; now it takes 1-1/8 in plate. This counts \
         with the two outer faces left as the plate comes. Dealers stock different sizes, so ask \
         yours."
    );
    // Only an inch list was read for this steel.
    let steel = hint(&b, &of("steel-a36")).expect("the hint");
    assert!(steel.contains("1 in plate is enough"), "{steel}");
    assert!(!steel.contains("25 mm plate"), "{steel}");
    // Nothing was read for brass.
    assert_eq!(hint(&b, &of("brass-c360")), None);
}

#[test]
fn the_named_height_fits_the_plate() {
    // 7/8 in is 22.225 mm: the text says 22.22, not 22.23.
    let b = block(120.0, 80.0, 22.9, 8.0);
    let text = hint(&b, &Settings::default()).expect("the hint");
    assert!(text.contains("At 22.22 mm or less, 7/8 in plate"), "{text}");
}

#[test]
fn a_height_that_a_plate_has_stays_silent() {
    for high in [10.0, 12.7, 20.0, 25.0, 25.4, 30.0] {
        let b = block(120.0, 80.0, high, 4.0);
        assert_eq!(hint(&b, &Settings::default()), None, "{high}");
    }
    // The thinner plate is far, or the thicker one is nearer.
    for high in [11.1, 18.0] {
        let b = block(120.0, 80.0, high, 4.0);
        assert_eq!(hint(&b, &Settings::default()), None, "{high}");
    }
}

#[test]
fn other_stock_than_plate_stays_silent() {
    // A bar, and a round.
    let s = Settings::default();
    assert_eq!(hint(&block(120.0, 40.0, 26.0, 8.0), &s), None);
    assert_eq!(hint(&disc(120.0, 26.0), &s), None);
    let b = block(120.0, 80.0, 26.0, 8.0);
    // The user named the stock, or has the outside cut too.
    let named = Settings {
        stock: Some([130.0, 90.0, 30.0]),
        ..Settings::default()
    };
    assert_eq!(hint(&b, &named), None);
    let faced = Settings {
        machine_stock_faces: true,
        ..Settings::default()
    };
    assert_eq!(hint(&b, &faced), None);
    // Turned about the tool it is the same plate.
    let turned = turned::turn(&b, 45.0);
    assert!(hint(&turned, &s).is_some());
}

#[test]
fn the_hint_costs_no_points() {
    let near = analyze("part", &block(120.0, 80.0, 26.0, 8.0), &Settings::default());
    let on = analyze("part", &block(120.0, 80.0, 25.0, 8.0), &Settings::default());
    let (near, on) = (near.expect("analyze"), on.expect("analyze"));
    assert_eq!(near.score, on.score);
    assert_eq!(near.report.findings.len(), on.report.findings.len());
}

#[test]
fn common_parts_stay_silent() {
    for name in [
        "plain_block",
        "clean",
        "thin_wall",
        "round_bar",
        "thin_plate",
    ] {
        let b = reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load");
        assert_eq!(hint(&b, &Settings::default()), None, "{name}");
    }
}

#[test]
fn every_language_keeps_the_sizes() {
    let b = block(120.0, 80.0, 26.0, 8.0);
    for tag in machinability::text::CATALOGS.others.iter().map(|o| o.0) {
        let text = with_language(tag, || hint(&b, &Settings::default())).expect("the hint");
        for size in ["26 mm", "25 mm", "30 mm", "25.4 mm", "1 in", "1-1/8 in"] {
            assert!(text.contains(size), "{tag}: {text}");
        }
    }
}
