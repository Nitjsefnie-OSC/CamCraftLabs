//! Which end mill of the Make it page cuts which place (CamCraftLabs#1412): a wide step beside a
//! small slot, a pocket with a neck, a short slit between two fingers, and small inside corners of
//! the outline.
//! Provenance: our own tests, on parts built here; the depths are worked out by hand.

mod common;
#[path = "common/shapes.rs"]
mod shapes;

use common::data;
use machinability::brep::Brep;
use machinability::geom::V;
use machinability::worksheet::{Answers, make, words};
use machinability::{Settings, reader};
use shapes::{P, Shape, Z, band, closed, down, up};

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

/// A side of an outline: its points, and the middle and the radius of a round one.
type Side = (Vec<P>, Option<(P, f64)>);

/// Twice the area of the triangle; more than 0 when it turns to the left.
fn turn(a: P, b: P, c: P) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The outline in triangles: an ear is cut off as long as there is one.
fn ears(line: &[P]) -> Vec<Vec<P>> {
    let (mut left, mut out) = (line.to_vec(), Vec::new());
    while left.len() > 3 {
        let n = left.len();
        let ear = |k: usize| [left[(k + n - 1) % n], left[k], left[(k + 1) % n]];
        let free = |k: &usize| {
            let [a, b, c] = ear(*k);
            let inside =
                |p: P| turn(a, b, p) >= 0.0 && turn(b, c, p) >= 0.0 && turn(c, a, p) >= 0.0;
            let mut others = left.iter().filter(|p| ![a, b, c].contains(*p));
            turn(a, b, c) > 1e-9 && !others.any(|p| inside(*p))
        };
        let k = (0..n).find(free).expect("an ear");
        out.push(ear(k).to_vec());
        left.remove(k);
    }
    out.push(left);
    out
}

/// The direction from `a` to `b`.
fn to(a: P, b: P) -> P {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    [d[0] / l, d[1] / l]
}

/// The points and the sides of the outline `corners`, which runs to the left. A corner with a radius
/// gets that round; it must be square.
fn outline(corners: &[(P, f64)]) -> (Vec<P>, Vec<Side>) {
    let n = corners.len();
    let mut line: Vec<P> = Vec::new();
    // Each side: its points, and the middle and the radius of a round one.
    let mut sides: Vec<Side> = Vec::new();
    for (i, (p, r)) in corners.iter().enumerate() {
        let (before, after) = (corners[(i + n - 1) % n].0, corners[(i + 1) % n].0);
        let (u, v) = (to(*p, before), to(*p, after));
        let arc: Vec<P> = if *r > 0.0 {
            let middle = [0, 1].map(|k| p[k] + (u[k] + v[k]) * r);
            let at = |i: usize| {
                let (s, c) = (i as f64 * 7.5).to_radians().sin_cos();
                [0, 1].map(|k| middle[k] - r * (v[k] * c + u[k] * s))
            };
            let arc: Vec<P> = (0..=12).map(at).collect();
            sides.push((arc.clone(), Some((middle, *r))));
            arc
        } else {
            vec![*p]
        };
        line.extend(arc);
        sides.push((Vec::new(), None));
    }
    // The straight sides run from the end of one corner to the start of the next.
    let all = closed(&line);
    let mut k = 0;
    for (points, round) in &mut sides {
        if round.is_some() {
            k += points.len() - 1;
        } else {
            *points = all[k..k + 2].to_vec();
            k += 1;
        }
    }
    (line, sides)
}

/// A part with the outline `corners`, which runs to the left, `h` thick. A corner with a radius
/// gets that round; it must be square and an inside corner. `lie` turns each point.
fn prism(corners: &[(P, f64)], h: f64, lie: fn(V) -> V) -> Brep {
    let (line, sides) = outline(corners);
    let mut s = Shape::default();
    let turned = |q: Vec<V>| -> Vec<V> { q.into_iter().map(lie).collect() };
    let flat = ears(&line);
    let level = |z: f64| {
        let up = move |t: &Vec<P>| -> Vec<V> { t.iter().map(|p| [p[0], p[1], z]).collect() };
        flat.iter().map(up).collect::<Vec<_>>()
    };
    let under = level(0.0).into_iter();
    let under = under.map(|t| turned(t.into_iter().rev().collect()));
    s.plane(lie([0.0, 0.0, -1.0]), under.collect());
    let over = level(h).into_iter().map(turned);
    s.plane(lie([0.0, 0.0, 1.0]), over.collect());
    for (points, round) in &sides {
        let quads = band(points, points, 0.0, h).into_iter().map(turned);
        if let Some((_, r)) = round {
            s.round(*r, quads.collect());
        } else {
            let d = to(points[0], points[1]);
            s.plane(lie([d[1], -d[0], 0.0]), quads.collect());
        }
    }
    let mut b = s.done();
    for (f, (_, round)) in b.faces.iter_mut().skip(2).zip(&sides) {
        if let Some((middle, _)) = round {
            f.origin = Some([middle[0], middle[1], 0.0]);
            f.concave = Some(true);
        }
    }
    b
}

fn sharp(points: &[P]) -> Vec<(P, f64)> {
    points.iter().map(|p| (*p, 0.0)).collect()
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

/// A block 80 x 50 x 20 with a pocket of two rooms, `deep` deep, and a slot 4 x 25, 3 deep, beside it.
/// The neck between the rooms has its middle at `at` and is `long` and `wide`.
fn rooms(deep: f64, at: P, long: f64, wide: f64) -> Brep {
    let (x0, x1) = (at[0] - long / 2.0, at[0] + long / 2.0);
    let (y0, y1) = (at[1] - wide / 2.0, at[1] + wide / 2.0);
    let pocket = [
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
    ];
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
    for (around, corners, deep) in [(left, &pocket[..], deep), (right, &slot[..], 3.0)] {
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
            if let Some((_, r)) = round {
                s.round(r, quads);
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
        if let Some((middle, _)) = round {
            f.origin = Some([middle[0], middle[1], 0.0]);
            f.concave = Some(true);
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
