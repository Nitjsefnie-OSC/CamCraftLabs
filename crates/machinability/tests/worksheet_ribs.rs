//! Two pockets of the same depth with a rib between them on the Make it page (CamCraftLabs#1420): the
//! metal between two pockets is no neck, and a real neck beside another pocket still counts.
//! Provenance: our own tests, on parts built here; the widths are worked out by hand.

#[path = "common/outlines.rs"]
mod outlines;
#[path = "common/shapes.rs"]
mod shapes;

use machinability::Settings;
use machinability::brep::Brep;
use machinability::reader::load;
use machinability::worksheet::{Answers, make, words};
use outlines::pockets;
use shapes::P;

const THICK: &str = "1/4 in (6.3 mm)";
/// Why the page stops for a place 4 mm wide and 15 mm deep.
const SHORT: &str = "would have to cut 15 mm deep";

/// The page, and if it has steps.
fn page(b: &Brep) -> (bool, String) {
    let s = make("part", b, &Settings::default(), &Answers::default()).expect("sheet");
    // The two ways to round 6.35.
    let text = words::text(&s, false).replace("(6.4 mm)", "(6.3 mm)");
    (s.ready, text)
}

/// The page is ready and cuts the pockets, `deep` deep, with `mill` only.
fn is_cut(b: &Brep, mill: &str, deep: f64) -> (bool, String) {
    let (ready, text) = page(b);
    let step =
        format!("Cut the pocket or step with the {mill} end mill, in layers, down to {deep} mm");
    let once = text.matches("Cut the pocket or step").count() == 1;
    (ready && text.contains(&step) && once, text)
}

/// The rectangle from `low` to `high` with the round `r` in each corner, from its corner `first` on.
fn room(low: P, high: P, r: f64, first: usize) -> Vec<(P, f64)> {
    let mut all = [low, [high[0], low[1]], high, [low[0], high[1]]].map(|p| (p, r));
    all.rotate_left(first);
    all.to_vec()
}

/// Two pockets with a rib `rib` wide between them, which lie beside each other for `over`.
fn staggered(r: f64, rib: f64, over: f64, deep: f64) -> Brep {
    let left = room([6.0, 22.0], [38.0, 45.0], r, 0);
    let right = room([38.0 + rib, 5.0], [74.0, 22.0 + over], r, 1);
    pockets(&[(&left, deep), (&right, deep)])
}

/// The lower right corner of one pocket and the upper left corner of the other one are less than
/// 7.06 mm apart, measured through the rib. The 1/4 in end mill fits everywhere in both.
#[test]
fn the_rib_between_two_pockets_is_no_neck() {
    let (right, text) = is_cut(&staggered(3.6, 2.0, 4.0, 15.0), THICK, 15.0);
    assert!(right, "{text}");
}

/// The 3/8 in end mill needs a place 9.53 / 0.9 = 10.6 mm wide, so it gets into a corner of R6.5; the
/// 1/4 in one is the thickest for the others.
#[test]
fn no_rib_between_two_pockets_changes_the_end_mill() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    let radii = [3.54, 3.6, 4.0, 5.0].map(|r| (r, THICK));
    for (r, mill) in radii.into_iter().chain([(6.5, "3/8 in (9.5 mm)")]) {
        for rib in [1.5, 2.0, 3.0, 5.0] {
            for over in [-1.0, 0.0, 2.0, 4.0, 6.0, 9.0, 16.0] {
                for deep in [9.0, 15.0] {
                    // The page knows no safe way to hold these.
                    if over > 8.0 && deep > 9.0 {
                        continue;
                    }
                    count += 1;
                    if !is_cut(&staggered(r, rib, over, deep), mill, deep).0 {
                        wrong.push((r, rib, over, deep));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {count}: {wrong:?}", wrong.len());
}

/// Two rooms with a neck 4 mm wide, and another pocket 2 mm beside them: the neck still stops the
/// page.
#[test]
fn a_neck_beside_another_pocket_still_counts() {
    for x in [20.0, 22.0, 24.0] {
        let rooms: Vec<(P, f64)> = vec![
            ([6.0, 6.0], 4.0),
            ([x, 6.0], 4.0),
            ([x, 23.0], 0.0),
            ([x + 2.0, 23.0], 0.0),
            ([x + 2.0, 6.0], 4.0),
            ([42.0, 6.0], 4.0),
            ([42.0, 44.0], 4.0),
            ([x + 2.0, 44.0], 4.0),
            ([x + 2.0, 27.0], 0.0),
            ([x, 27.0], 0.0),
            ([x, 44.0], 4.0),
            ([6.0, 44.0], 4.0),
        ];
        let other = room([44.0, 6.0], [74.0, 44.0], 4.0, 1);
        let (ready, text) = page(&pockets(&[(&rooms, 15.0), (&other, 15.0)]));
        assert!(!ready && text.contains(SHORT), "{x}: {text}");
    }
}

/// Two halves of a mold that lie on each other: seen from the face of the lower one, the outer sides
/// of the upper one show their back. They are no walls, and there is no narrow place before them.
#[test]
fn the_back_of_a_side_is_no_wall() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/mold/make");
    for name in ["resin-boss", "thick-permanent", "thick-zamak"] {
        let part = load(&format!("{dir}/{name}.halves.brep.json")).expect("a stored part");
        let (ready, text) = page(&part);
        assert!(
            !ready && !text.contains("One place is only"),
            "{name}: {text}"
        );
    }
}

/// Two rooms with a neck 4 mm wide between flat walls with sharp corners, turned: the shortest lines
/// can run along other walls, and rounding must not take them for lines through metal.
#[test]
fn a_turned_neck_keeps_its_width() {
    let line: [P; 12] = [
        [-20.0, -10.0],
        [-3.0, -10.0],
        [-3.0, -2.0],
        [3.0, -2.0],
        [3.0, -10.0],
        [20.0, -10.0],
        [20.0, 10.0],
        [3.0, 10.0],
        [3.0, 2.0],
        [-3.0, 2.0],
        [-3.0, 10.0],
        [-20.0, 10.0],
    ];
    for degrees in [0.0, 7.0, 13.0, 17.0, 23.0, 30.0, 33.0_f64] {
        let (s, c) = degrees.to_radians().sin_cos();
        let turned = line.map(|[x, y]| {
            // The outer corners are round, the neck is sharp.
            let r = if x.abs() > 19.0 || y.abs() > 9.0 {
                4.0
            } else {
                0.0
            };
            ([40.0 + x * c - y * s, 25.0 + x * s + y * c], r)
        });
        let (ready, text) = page(&pockets(&[(&turned, 15.0)]));
        assert!(!ready && text.contains(SHORT), "{degrees}: {text}");
    }
}
