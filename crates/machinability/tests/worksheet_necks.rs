//! Narrow places in a pocket on the Make it page (CamCraftLabs#1412, CamCraftLabs#1420): a neck
//! between two rooms, a tooth that ends close to a corner or a wall, and the end mills the page
//! takes when the neck is the only narrow place of the part.
//! Provenance: our own tests, on parts built here; the widths are worked out by hand.

#[path = "common/outlines.rs"]
mod outlines;
#[path = "common/shapes.rs"]
mod shapes;

use machinability::Settings;
use machinability::brep::Brep;
use machinability::worksheet::{Answers, make, words};
use outlines::{Round, ears, outline, to};
use shapes::{P, Shape, Z, band, down, up};

const STRONG: &str = "1/4 in (6.3 mm) end mill";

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

/// The outline of a pocket of two rooms. The neck between them has its middle at `at` and is
/// `long` and `wide`.
fn two_rooms(at: P, long: f64, wide: f64) -> Vec<(P, f64)> {
    let (x0, x1) = (at[0] - long / 2.0, at[0] + long / 2.0);
    let (y0, y1) = (at[1] - wide / 2.0, at[1] + wide / 2.0);
    vec![
        ([6.0, 8.0], 4.0),
        ([x0, 8.0], 4.0),
        ([x0, y0], 0.0),
        ([x1, y0], 0.0),
        ([x1, 8.0], 4.0),
        ([50.0, 8.0], 4.0),
        ([50.0, 42.0], 4.0),
        ([x1, 42.0], 4.0),
        ([x1, y1], 0.0),
        ([x0, y1], 0.0),
        ([x0, 42.0], 4.0),
        ([6.0, 42.0], 4.0),
    ]
}

/// A pocket of two rooms, `deep` deep, beside a slot.
fn rooms(deep: f64, at: P, long: f64, wide: f64) -> Brep {
    beside_a_slot(&two_rooms(at, long, wide), deep)
}

/// A pocket of two rooms, `deep` deep, and no other place of the part: the neck is the only narrow
/// place there is (CamCraftLabs#1420).
fn rooms_alone(deep: f64, at: P, long: f64, wide: f64) -> Brep {
    alone(&two_rooms(at, long, wide), deep)
}

/// A block 80 x 50 x 20 with one pocket `deep` deep, and nothing else cut into it.
fn alone(pocket: &[(P, f64)], deep: f64) -> Brep {
    let block = [[0.0, 0.0], [80.0, 0.0], [80.0, 50.0], [0.0, 50.0]];
    let mut s = Shape::default();
    let under = down(&block, 0.0);
    s.plane([0.0, 0.0, -1.0], vec![under]);
    let outer = [
        (vec![[0.0, 0.0], [80.0, 0.0]], [0.0, -1.0, 0.0]),
        (vec![[80.0, 0.0], [80.0, 50.0]], [1.0, 0.0, 0.0]),
        (vec![[80.0, 50.0], [0.0, 50.0]], [0.0, 1.0, 0.0]),
        (vec![[0.0, 50.0], [0.0, 0.0]], [-1.0, 0.0, 0.0]),
    ];
    for (line, n) in outer {
        s.plane(n, band(&line, &line, 0.0, 20.0));
    }
    let (line, sides) = outline(pocket);
    // The top runs round the block, goes over to the pocket, and round it the other way.
    let hole = line[..1].iter().chain(line.iter().rev());
    let ring = block.iter().chain(&block[..1]).chain(hole);
    let top = ears(&ring.copied().collect::<Vec<P>>());
    let floor = ears(&line).into_iter().map(|t| up(&t, 20.0 - deep));
    s.plane(Z, floor.collect());
    let mut rounds = vec![None];
    for (points, round) in sides {
        let back: Vec<P> = points.iter().rev().copied().collect();
        let quads = band(&back, &back, 20.0 - deep, 20.0);
        if let Some(round) = round {
            s.round(round.r, quads);
        } else {
            let d = to(points[0], points[1]);
            s.plane([-d[1], d[0], 0.0], quads);
        }
        rounds.push(round);
    }
    s.plane(Z, top.into_iter().map(|t| up(&t, 20.0)).collect());
    let mut b = s.done();
    // The underside and the four outer sides come first.
    for (f, round) in b.faces.iter_mut().skip(5).zip(rounds) {
        if let Some(Round { middle, left, .. }) = round {
            f.origin = Some([middle[0], middle[1], 0.0]);
            f.concave = Some(left);
        }
    }
    b
}

/// A block 80 x 50 x 20 with a pocket `deep` deep, and a slot 4 x 25, 3 deep, beside it.
fn beside_a_slot(pocket: &[(P, f64)], deep: f64) -> Brep {
    let slot = [[62.0, 12.0], [66.0, 12.0], [66.0, 37.0], [62.0, 37.0]].map(|p| (p, 1.9));
    let block = |x0: f64, x1: f64| [[x0, 0.0], [x1, 0.0], [x1, 50.0], [x0, 50.0]];
    let (left, right) = (block(0.0, 54.0), block(54.0, 80.0));
    let mut s = Shape::default();
    let under = [left, right].map(|p| down(&p, 0.0));
    s.plane([0.0, 0.0, -1.0], under.to_vec());
    // The long sides have a point at 54, as the top has.
    let long = |y: f64, x: [f64; 3]| x.map(|x| [x, y]).to_vec();
    let outer = [
        (long(0.0, [0.0, 54.0, 80.0]), [0.0, -1.0, 0.0]),
        (vec![[80.0, 0.0], [80.0, 50.0]], [1.0, 0.0, 0.0]),
        (long(50.0, [80.0, 54.0, 0.0]), [0.0, 1.0, 0.0]),
        (vec![[0.0, 50.0], [0.0, 0.0]], [-1.0, 0.0, 0.0]),
    ];
    for (line, n) in outer {
        s.plane(n, band(&line, &line, 0.0, 20.0));
    }
    let mut top = Vec::new();
    let mut rounds = Vec::new();
    for (around, corners, deep) in [(left, pocket, deep), (right, &slot[..], 3.0)] {
        let (line, sides) = outline(corners);
        // The top runs round the block, goes over to the hole, and round it the other way.
        let hole = line[..1].iter().chain(line.iter().rev());
        let ring = around.iter().chain(&around[..1]).chain(hole);
        top.extend(ears(&ring.copied().collect::<Vec<P>>()));
        let floor = ears(&line).into_iter().map(|t| up(&t, 20.0 - deep));
        s.plane(Z, floor.collect());
        rounds.push(None);
        for (points, round) in sides {
            let back: Vec<P> = points.iter().rev().copied().collect();
            let quads = band(&back, &back, 20.0 - deep, 20.0);
            if let Some(round) = round {
                s.round(round.r, quads);
            } else {
                let d = to(points[0], points[1]);
                s.plane([-d[1], d[0], 0.0], quads);
            }
            rounds.push(round);
        }
    }
    s.plane(Z, top.into_iter().map(|t| up(&t, 20.0)).collect());
    let mut b = s.done();
    // The underside and the four outer sides come first.
    for (f, round) in b.faces.iter_mut().skip(5).zip(rounds) {
        if let Some(Round { middle, left, .. }) = round {
            f.origin = Some([middle[0], middle[1], 0.0]);
            f.concave = Some(left);
        }
    }
    b
}

/// The thick end mill does not go through a neck of 4 mm, wherever the neck is and however short.
/// The probes on the floor are too far apart to find each of these.
#[test]
fn a_neck_in_a_pocket_stops_the_thick_end_mill() {
    let mut wrong = Vec::new();
    for long in [2.0, 8.0, 10.0] {
        for x in [26.0, 28.0, 31.0] {
            for y in [21.0, 25.0, 28.0] {
                let (ready, text) = page(&rooms(15.0, [x, y], long, 4.0));
                if ready || !text.contains("would have to cut 15 mm deep") {
                    wrong.push((long, x, y));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of 27: {wrong:?}", wrong.len());
}

/// Not so deep, the small end mill cuts the pocket with the neck.
#[test]
fn a_pocket_with_a_neck_goes_to_the_small_end_mill() {
    let text = steps(&rooms(9.0, [28.0, 25.0], 8.0, 4.0));
    assert!(text.contains("in layers, down to 9 mm"), "{text}");
    let wrong = format!("Cut the pocket or step with the {STRONG}");
    assert!(!text.contains(&wrong), "{text}");
}

/// A neck that the thick end mill goes through changes nothing.
#[test]
fn a_wide_neck_keeps_the_thick_end_mill() {
    let text = steps(&rooms(15.0, [28.0, 25.0], 8.0, 12.0));
    let wide = format!("Cut the pocket or step with the {STRONG}, in layers, down to 15 mm");
    assert!(text.contains(&wide), "{text}");
}

/// A pocket 15 deep with a tooth `2 * r` wide, whose end is a half circle about `[x, 20]`, and an
/// outward corner that stands `gap` before that end, at 45 degrees.
fn tooth(x: f64, r: f64, gap: f64) -> Brep {
    let corner = (r + gap) * std::f64::consts::FRAC_1_SQRT_2;
    let (cx, cy) = (x + corner, 20.0 + corner);
    let pocket = [
        ([2.0, 4.0], 4.0),
        ([x - r, 4.0], 4.0),
        ([x - r, 20.0 + r], r),
        ([x + r, 20.0 + r], r),
        ([x + r, 4.0], 4.0),
        ([52.0, 4.0], 4.0),
        ([52.0, cy], 4.0),
        ([cx, cy], 0.0),
        ([cx, 46.0], 4.0),
        ([2.0, 46.0], 4.0),
    ];
    beside_a_slot(&pocket, 15.0)
}

/// At the corner neither wall faces the round end: the narrowest place starts where they meet.
#[test]
fn a_round_end_before_a_corner_stops_the_thick_end_mill() {
    let mut wrong = Vec::new();
    for (r, gap) in [(6.0, 6.0), (8.0, 5.0), (10.0, 4.0)] {
        for x in [21.0, 24.0, 27.0] {
            let (ready, text) = page(&tooth(x, r, gap));
            if ready || !text.contains("would have to cut 15 mm deep") {
                wrong.push((r, gap, x));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of 9: {wrong:?}", wrong.len());
}

/// 9 mm before the corner there is room for the thick end mill.
#[test]
fn a_round_end_far_from_a_corner_keeps_the_thick_end_mill() {
    for x in [21.0, 24.0, 27.0] {
        let text = steps(&tooth(x, 8.0, 9.0));
        let wide = format!("Cut the pocket or step with the {STRONG}, in layers, down to 15 mm");
        assert!(text.contains(&wide), "{x}: {text}");
    }
}

/// The end of a room 8.5 to 10 wide has two corners R4 (CamCraftLabs#1431). A line from one corner to
/// the other is shorter than the room is wide, and that is no narrow place.
#[test]
fn round_corners_at_the_end_of_a_room_keep_the_thick_end_mill() {
    let mut wrong = Vec::new();
    for x in [20.5, 21.0, 21.5, 22.0, 22.5, 23.0] {
        let (ready, text) = page(&tooth(x, 10.0, 9.0));
        let wide = format!("Cut the pocket or step with the {STRONG}, in layers, down to 15 mm");
        if !ready || !text.contains(&wide) {
            wrong.push(x);
        }
    }
    assert!(wrong.is_empty(), "{} of 6: {wrong:?}", wrong.len());
}

/// The same room 5.5 to 7 wide is too narrow for the thick end mill, with its round corners too.
#[test]
fn a_narrow_room_with_round_corners_stops_the_thick_end_mill() {
    let mut wrong = Vec::new();
    for x in [17.5, 18.0, 18.5, 19.0] {
        let wide = x - 12.0;
        let r = wide / 2.0 - 0.1;
        let pocket = [
            ([2.0, 4.0], r),
            ([x - 10.0, 4.0], r),
            ([x - 10.0, 30.0], 0.0),
            ([x + 10.0, 30.0], 0.0),
            ([x + 10.0, 4.0], 4.0),
            ([52.0, 4.0], 4.0),
            ([52.0, 46.0], 4.0),
            ([2.0, 46.0], 4.0),
        ];
        let (ready, text) = page(&beside_a_slot(&pocket, 15.0));
        if ready || !text.contains("would have to cut 15 mm deep") {
            wrong.push(wide);
        }
    }
    assert!(wrong.is_empty(), "{} of 4: {wrong:?}", wrong.len());
}

/// A tooth 10 wide with a point of 30 degrees, 4 mm before a flat wall: its sides do not face it.
#[test]
fn a_point_before_a_wall_stops_the_thick_end_mill() {
    let mut wrong = Vec::new();
    let long = 5.0 / 15.0_f64.to_radians().tan();
    for x in 21..30 {
        let x = f64::from(x);
        let pocket = [
            ([2.0, 4.0], 4.0),
            ([x - 5.0, 4.0], 0.0),
            ([x - 5.0, 42.0 - long], 0.0),
            ([x, 42.0], 0.0),
            ([x + 5.0, 42.0 - long], 0.0),
            ([x + 5.0, 4.0], 0.0),
            ([52.0, 4.0], 4.0),
            ([52.0, 46.0], 4.0),
            ([2.0, 46.0], 4.0),
        ];
        let (ready, text) = page(&beside_a_slot(&pocket, 15.0));
        if ready || !text.contains("would have to cut 15 mm deep") {
            wrong.push(x);
        }
    }
    assert!(wrong.is_empty(), "{} of 9: {wrong:?}", wrong.len());
}

/// With no other narrow place in the part, the neck alone decides the end mills: the pocket of
/// 9 mm goes to the 1/8 in end mill, wherever the neck is and however short (CamCraftLabs#1420).
#[test]
fn a_neck_alone_gives_the_pocket_to_the_small_end_mill() {
    let mut wrong = Vec::new();
    for long in [2.0, 8.0] {
        for x in [26.0, 28.0, 31.0] {
            for y in [21.0, 25.0, 28.0] {
                let (ready, text) = page(&rooms_alone(9.0, [x, y], long, 4.0));
                if !ready
                    || !text.contains("in layers, down to 9 mm")
                    || text.contains(&format!("Cut the pocket or step with the {STRONG}"))
                {
                    wrong.push((long, x, y));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of 18: {wrong:?}", wrong.len());
}

/// At 15 mm deep the 1/8 in end mill would have to cut deeper than four times its size, and the
/// 1/4 in one does not go through the neck: the page stops at every place and length
/// (CamCraftLabs#1420).
#[test]
fn a_deep_pocket_with_a_neck_alone_stops_the_page() {
    let mut wrong = Vec::new();
    for long in [2.0, 8.0] {
        for x in [26.0, 28.0, 31.0] {
            for y in [21.0, 25.0, 28.0] {
                let (ready, text) = page(&rooms_alone(15.0, [x, y], long, 4.0));
                if ready || !text.contains("would have to cut 15 mm deep") {
                    wrong.push((long, x, y));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of 18: {wrong:?}", wrong.len());
}
