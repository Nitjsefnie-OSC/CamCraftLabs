//! Round inside corners of less than 90 degrees in a pocket on the Make it page (CamCraftLabs#1420):
//! the two walls of such a corner are near each other where its round starts, and that is no neck.
//! Provenance: our own tests, on parts built here; the widths are worked out by hand.

#[path = "common/outlines.rs"]
mod outlines;
#[path = "common/shapes.rs"]
mod shapes;

use machinability::Settings;
use machinability::brep::Brep;
use machinability::worksheet::{Answers, make, words};
use outlines::alone;
use shapes::P;

const THICK: &str = "1/4 in (6.3 mm)";
const THIN: &str = "1/8 in (3.2 mm)";

/// The page, and if it has steps.
fn page(b: &Brep) -> (bool, String) {
    let s = make("part", b, &Settings::default(), &Answers::default()).expect("sheet");
    // The two ways to round 6.35.
    let text = words::text(&s, false).replace("(6.4 mm)", "(6.3 mm)");
    (s.ready, text)
}

/// The page is ready and cuts the pocket, `deep` deep, with `mill`.
fn is_cut(b: &Brep, mill: &str, deep: f64) -> (bool, String) {
    let (ready, text) = page(b);
    let step = format!("Cut the pocket or step with the {mill} end mill, in layers");
    let down = format!("in layers, down to {deep} mm");
    (ready && text.contains(&step) && text.contains(&down), text)
}

/// A pocket with these corners, all with the round `r`.
fn pocket(corners: &[P], r: f64, deep: f64) -> Brep {
    let corners: Vec<(P, f64)> = corners.iter().map(|p| (*p, r)).collect();
    alone(&corners, deep)
}

/// A right triangle: two of its corners have 45 degrees.
const RIGHT: [P; 3] = [[8.0, 6.0], [46.0, 6.0], [8.0, 44.0]];

/// The 1/4 in end mill has a radius of 3.175 mm and gets into a corner of R3.75. The ends of that
/// round are 2 x 3.75 x cos(22.5 degrees) = 6.93 mm apart.
#[test]
fn a_deep_triangle_keeps_the_thick_end_mill() {
    let (right, text) = is_cut(&pocket(&RIGHT, 3.75, 15.0), THICK, 15.0);
    assert!(right, "{text}");
}

/// The 1/8 in end mill has a radius of 1.59 mm and gets into a corner of R1.9.
#[test]
fn a_triangle_with_small_rounds_is_cut_with_the_thin_end_mill() {
    let (right, text) = is_cut(&pocket(&RIGHT, 1.9, 9.0), THIN, 9.0);
    assert!(right, "{text}");
}

/// Triangles with the angle `top`, even or with one upright side: the page is ready for each round
/// that an end mill gets into. An end mill needs a place 1 / 0.9 of its size wide, so the 1/4 in one
/// needs R3.53 and the 1/8 in one R1.77.
#[test]
fn a_corner_of_any_angle_is_no_neck() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for top in [
        20.0, 30.0, 40.0, 45.0, 50.0, 55.0, 59.0, 60.0, 61.0, 70.0_f64,
    ] {
        let half = 38.0 * (top / 2.0).to_radians().tan();
        let lean = 38.0 * top.to_radians().tan();
        let even = [[40.0 - half, 6.0], [40.0 + half, 6.0], [40.0, 44.0]];
        let upright = [[6.0, 6.0], [6.0 + lean, 6.0], [6.0, 44.0]];
        for (what, corners) in [("even", even), ("one upright side", upright)] {
            // The longer ones do not fit in the block.
            if corners[1][0] > 74.0 {
                continue;
            }
            for (r, deep, mill) in [
                (3.54, 15.0, THICK),
                (3.75, 15.0, THICK),
                (4.0, 15.0, THICK),
                (1.78, 9.0, THIN),
                (1.9, 9.0, THIN),
                (2.0, 9.0, THIN),
            ] {
                // The round of the narrow triangles is as large as the pocket.
                if top < 30.0 && r > 3.0 {
                    continue;
                }
                count += 1;
                if !is_cut(&pocket(&corners, r, deep), mill, deep).0 {
                    wrong.push((what, top, r));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {count}: {wrong:?}", wrong.len());
}

/// A room with a slot 15 mm deep that gets a little narrower, to 4 mm. `end` goes from the right side of
/// the slot to the left one, on a round `r` about `middle`.
fn slot(end: &[P], middle: P, r: f64) -> Brep {
    let mut corners: Vec<(P, f64)> = vec![
        ([6.0, 6.0], 4.0),
        ([50.0, 6.0], 4.0),
        ([50.0, 28.0], 4.0),
        ([30.4, 28.0], 0.0),
    ];
    corners.extend(end.iter().map(|p| (*p, 0.0)));
    corners.extend([([25.6, 28.0], 0.0), ([6.0, 28.0], 4.0)]);
    let mut b = alone(&corners, 15.0);
    let on_round = |v: &[f64; 3]| ((v[0] - middle[0]).hypot(v[1] - middle[1]) - r).abs() < 1e-6;
    let mut count = 0;
    for f in &mut b.faces {
        if f.vertices.iter().all(on_round) {
            f.kind = "cylinder".into();
            f.axis = Some([0.0, 0.0, 1.0]);
            f.radius = Some(r);
            f.concave = Some(true);
            f.origin = Some([middle[0], middle[1], 0.0]);
            count += 1;
        }
    }
    assert_eq!(count, end.len() - 1, "the pieces of the round");
    b
}

/// The sides of the slot do not run into the round at its end without a bend. So the slot is 4 mm
/// wide there, and not as wide as the round: not with a flat round (R50), and not with one that is
/// wider than the slot (R5), as in a keyhole.
#[test]
fn a_round_at_the_end_of_a_slot_does_not_hide_the_slot() {
    let flat = slot(
        &[[30.0, 42.0], [26.0, 42.0]],
        [28.0, 42.0 - (50.0_f64.powi(2) - 4.0).sqrt()],
        50.0,
    );
    let start = 0.4_f64.asin();
    let middle = [28.0, 38.0 + 5.0 * start.cos()];
    let turn = 2.0 * (std::f64::consts::PI - start);
    let point = |i: i32| {
        let (x, y) = (start + turn * f64::from(i) / 40.0).sin_cos();
        [middle[0] + 5.0 * x, middle[1] - 5.0 * y]
    };
    let keyhole = slot(&(0..=40).map(point).collect::<Vec<P>>(), middle, 5.0);
    for (what, b) in [("flat", flat), ("keyhole", keyhole)] {
        let (ready, text) = page(&b);
        let short = "would have to cut 15 mm deep";
        assert!(!ready && text.contains(short), "{what}: {text}");
    }
}
