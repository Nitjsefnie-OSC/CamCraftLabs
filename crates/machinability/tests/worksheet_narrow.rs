//! Which end mill of the Make it page cuts which place (CamCraftLabs#1412): a wide step beside a
//! small slot, a short slit between two fingers, and small inside corners of the outline.
//! Provenance: our own tests, on parts built here; the depths are worked out by hand.

mod common;
#[path = "common/outlines.rs"]
mod outlines;
#[path = "common/shapes.rs"]
mod shapes;

use common::data;
use machinability::brep::Brep;
use machinability::worksheet::{Answers, make, words};
use machinability::{Settings, reader};
use outlines::{prism, sharp};

const STRONG: &str = "1/4 in (6.3 mm) end mill";
const SMALL: &str = "1/8 in (3.2 mm) end mill";

/// The page, and if it has steps.
fn page(b: &Brep) -> (bool, String) {
    let s = make("part", b, &Settings::default(), &Answers::default()).expect("sheet");
    // The two ways to round 6.35.
    let text = words::text(&s, false).replace("(6.4 mm)", "(6.3 mm)");
    (s.ready, text)
}

fn steps(b: &Brep) -> String {
    let (ready, text) = page(b);
    assert!(ready, "{text}");
    text
}

fn stops(b: &Brep) -> String {
    let (ready, text) = page(b);
    assert!(!ready, "{text}");
    text
}

/// A block 60 x 40 x 20 with an open step 20 mm wide and `step` down at one end, and a slot 4 mm
/// wide and `slot` deep in the top.
fn step_and_slot(step: f64, slot: f64) -> Brep {
    let points = [
        [0.0, 0.0],
        [60.0, 0.0],
        [60.0, 20.0 - step],
        [40.0, 20.0 - step],
        [40.0, 20.0],
        [22.0, 20.0],
        [22.0, 20.0 - slot],
        [18.0, 20.0 - slot],
        [18.0, 20.0],
        [0.0, 20.0],
    ];
    prism(&sharp(&points), 40.0, |v| [v[0], -v[2], v[1]])
}

/// The first end mill cuts the wide step, and only the slot needs the small one.
#[test]
fn a_wide_step_beside_a_small_slot_gets_its_steps() {
    let text = steps(&step_and_slot(15.0, 3.0));
    let wide = format!("Cut the pocket or step with the {STRONG}, in layers, down to 15 mm");
    assert!(text.contains(&wide), "{text}");
    let narrow =
        format!("that the {STRONG} does not get into with the {SMALL}, in layers, down to 3 mm");
    assert!(text.contains(&narrow), "{text}");
}

/// A slot that is as deep as the step is too deep for the small end mill, also beside a wide step.
#[test]
fn a_narrow_deep_place_still_stops_the_page() {
    for step in [5.0, 15.0] {
        let text = stops(&step_and_slot(step, 15.0));
        assert!(text.contains(SMALL), "{step}: {text}");
        assert!(
            text.contains("would have to cut 15 mm deep"),
            "{step}: {text}"
        );
    }
}

/// A plate 80 x 81 x 10 with two fingers 10 mm wide and 4 mm apart, which pass each other over
/// `overlap`. Every other place is wide.
fn fingers(overlap: f64) -> Brep {
    let (right, left) = (48.0 - overlap, 48.0);
    let corners = [
        ([0.0, 0.0], 0.0),
        ([80.0, 0.0], 0.0),
        ([80.0, 67.0], 0.0),
        ([right, 67.0], 0.0),
        ([right, 57.0], 0.0),
        ([70.0, 57.0], 5.0),
        ([70.0, 45.0], 5.0),
        ([10.0, 45.0], 5.0),
        ([10.0, 71.0], 5.0),
        ([left, 71.0], 0.0),
        ([left, 81.0], 0.0),
        ([0.0, 81.0], 0.0),
    ];
    prism(&corners, 10.0, |v| v)
}

/// With 10 mm no ray from the middle of a triangle meets the other finger.
#[test]
fn a_slit_counts_however_short_it_is() {
    for overlap in [2.0, 10.0, 30.0] {
        let text = steps(&fingers(overlap));
        let want = format!("Cut the opening through with the {SMALL}");
        assert!(text.contains(&want), "{overlap}: {text}");
    }
}

/// Fingers that end before they pass each other leave no slit.
#[test]
fn fingers_that_do_not_pass_each_other_have_no_slit() {
    let text = steps(&fingers(-10.0));
    assert!(!text.contains("1/8 in"), "{text}");
}

/// An L-shaped plate 60 x 60 with legs 20 mm wide, `h` thick, and the inside corner `r`.
fn angle(h: f64, r: f64) -> Brep {
    let corners = [
        ([0.0, 0.0], 0.0),
        ([60.0, 0.0], 0.0),
        ([60.0, 20.0], 0.0),
        ([20.0, 20.0], r),
        ([20.0, 60.0], 0.0),
        ([0.0, 60.0], 0.0),
    ];
    prism(&corners, h, |v| v)
}

/// The small end mill cuts 12.7 mm deep at most: the corner of a plate of 10 mm (10.5 with the rest
/// of the block), but not of one of 20 mm.
#[test]
fn a_small_corner_of_the_outline_is_cut_or_named() {
    let low = steps(&angle(10.0, 2.0));
    let want =
        format!("inside corners of the outline with the {SMALL}, in layers, down to 10.5 mm");
    assert!(low.contains(&want), "{low}");
    let high = steps(&angle(20.0, 2.0));
    let want = "Metal stays in the tight inside corners of the outline (radius 2 mm)";
    assert!(high.contains(want), "{high}");
    assert!(!high.contains("1/8 in"), "{high}");
    // The strong end mill gets into a corner of 5 mm.
    let round = steps(&angle(10.0, 5.0));
    assert!(!round.contains("corners of the outline"), "{round}");
}

/// The corners of a pocket are cut with its floor, as before.
#[test]
fn a_pocket_with_small_corners_keeps_one_end_mill() {
    let cover = reader::load(&data("make-it/cover.brep.json")).expect("load");
    let text = steps(&cover);
    assert_eq!(text.matches("Cut the pocket or step").count(), 1, "{text}");
    assert!(!text.contains("Cut the narrow places"), "{text}");
}
