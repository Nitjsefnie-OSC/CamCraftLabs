//! The way of the melt inside the part (MOLD-FLOW, CamCraftLabs#1471) on bodies whose way is worked
//! out by hand. Provenance: our own tests.

use mold::melt::{Melt, Miss, melt};
use mold::mesh::Tri;

type P = [f64; 2];
const UP: [f64; 3] = [0.0, 0.0, 1.0];

/// The error that docs/mold.md states for the ratio and the length on these bodies.
const ERROR: f64 = 0.03;

/// A plate with the outline `out` and one hole, from Z 0 to `top`. The outline and the hole have
/// the same number of points, and point k of one sees point k of the other.
fn ring(out: &[P], hole: &[P], top: f64) -> Vec<Tri> {
    let n = out.len();
    let at = |p: P, z: f64| [p[0], p[1], z];
    let mut t = Vec::new();
    let mut quad = |a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]| {
        t.push([a, b, c]);
        t.push([a, c, d]);
    };
    for k in 0..n {
        let m = (k + 1) % n;
        let (a, b, c, d) = (out[k], out[m], hole[m], hole[k]);
        quad(at(a, 0.0), at(b, 0.0), at(b, top), at(a, top));
        quad(at(d, 0.0), at(d, top), at(c, top), at(c, 0.0));
        quad(at(a, top), at(b, top), at(c, top), at(d, top));
        quad(at(a, 0.0), at(d, 0.0), at(c, 0.0), at(b, 0.0));
    }
    t
}

/// A body with the outline `out` (against the clock, seen from above) from Z 0 to `top`; `tops` are
/// triangles of the outline's points.
fn prism(out: &[P], tops: &[[usize; 3]], top: f64) -> Vec<Tri> {
    let at = |k: usize, z: f64| [out[k][0], out[k][1], z];
    let mut t = Vec::new();
    for k in 0..out.len() {
        let m = (k + 1) % out.len();
        t.push([at(k, 0.0), at(m, 0.0), at(m, top)]);
        t.push([at(k, 0.0), at(m, top), at(k, top)]);
    }
    for [a, b, c] in tops {
        t.push([at(*a, top), at(*b, top), at(*c, top)]);
        t.push([at(*a, 0.0), at(*c, 0.0), at(*b, 0.0)]);
    }
    t
}

fn plate(x: f64, y: f64, z: f64) -> Vec<Tri> {
    prism(
        &[[0.0, 0.0], [x, 0.0], [x, y], [0.0, y]],
        &[[0, 1, 2], [0, 2, 3]],
        z,
    )
}

/// A U with arms `arm` wide and `long` long, `gap` apart, and a web `arm` high at the bottom.
fn u(arm: f64, gap: f64, long: f64) -> Vec<Tri> {
    let (a, b, c) = (arm, arm + gap, 2.0 * arm + gap);
    let out = [
        [0.0, 0.0],
        [c, 0.0],
        [c, long],
        [b, long],
        [b, arm],
        [a, arm],
        [a, long],
        [0.0, long],
    ];
    let tops = [
        [0, 1, 4],
        [0, 4, 5],
        [1, 2, 3],
        [1, 3, 4],
        [0, 5, 6],
        [0, 6, 7],
    ];
    prism(&out, &tops, 2.0)
}

/// A point turned about X, Y and Z.
fn turned(p: [f64; 3]) -> [f64; 3] {
    let mut p = p;
    for (a, b, t) in [(1, 2, 0.4_f64), (0, 2, 0.7), (0, 1, 0.3)] {
        let (s, c) = t.sin_cos();
        (p[a], p[b]) = (c * p[a] - s * p[b], s * p[a] + c * p[b]);
    }
    p
}

fn near(what: &str, got: f64, want: f64) {
    let off = got / want - 1.0;
    println!("{what}: {got:.2}, by hand {want:.2}, {:+.2} %", 100.0 * off);
    assert!(off.abs() <= ERROR, "{what}: {got} is not {want}");
}

/// The way in the body as it stands and turned, against the length and the ratio by hand.
fn check(what: &str, tris: &[Tri], gate: [f64; 3], wall: f64, (mm, ratio): (f64, f64)) -> Melt {
    let there = melt(tris, gate, wall, UP).expect(what);
    let round: Vec<Tri> = tris.iter().map(|t| t.map(turned)).collect();
    let slant = melt(&round, turned(gate), wall, turned(UP)).expect(what);
    for (how, m) in [("", &there), (" turned", &slant)] {
        near(&format!("{what}{how}, mm"), m.last[0].length_mm, mm);
        near(&format!("{what}{how}, ratio"), m.last[0].ratio, ratio);
    }
    there
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

#[test]
fn a_plate_is_a_straight_way_to_its_far_corners() {
    let t = plate(100.0, 40.0, 2.0);
    let mm = (100f64.powi(2) + 20f64.powi(2) + 1.0).sqrt();
    let m = check("plate", &t, [0.0, 20.0, 1.0], 2.0, (mm, mm / 2.0));
    // The two far corners are equally far, on both faces: two places, not four.
    assert_eq!(m.last.len(), 2, "{:?}", m.last);
    for p in &m.last {
        assert_eq!(p.at[0], 100.0);
    }
    assert!((m.last[0].at[1] - m.last[1].at[1]).abs() > 39.0);
    assert!(m.weld_lines.is_empty());
}

/// Down the inside of one arm (90 mm), 20 mm across, and up to the outer corner of the other tip.
#[test]
fn a_u_is_followed_round_its_bend() {
    let mm = 90f64.hypot(5.0) + 20.0 + (90f64.powi(2) + 10f64.powi(2) + 1.0).sqrt();
    let t = u(10.0, 20.0, 100.0);
    let m = check("U", &t, [5.0, 100.0, 1.0], 2.0, (mm, mm / 2.0));
    // The straight line through the air is 35 mm to that tip.
    assert!(dist(m.last[0].at, [40.0, 100.0, 1.0]) < 1.5, "{:?}", m.last);
    assert!(m.weld_lines.is_empty(), "{:?}", m.weld_lines);
}

#[test]
fn a_slit_narrower_than_a_cell_is_not_crossed() {
    let mm = 50f64.hypot(5.0) + 0.2 + (50f64.powi(2) + 10f64.powi(2) + 1.0).sqrt();
    let t = u(10.0, 0.2, 60.0);
    let m = check("slit", &t, [5.0, 60.0, 1.0], 2.0, (mm, mm / 2.0));
    assert!(m.cell_mm > 0.2, "{}", m.cell_mm);
}

/// A round ring, 80 mm outside and 50 mm inside: a straight line that touches the hole, along the
/// hole, and a straight line to the far side.
#[test]
fn a_ring_is_followed_round_its_hole_and_the_fronts_meet_behind_it() {
    let circle = |r: f64| -> Vec<P> {
        (0..180)
            .map(|k| (f64::from(k) * 2.0).to_radians())
            .map(|a| [r * a.cos(), r * a.sin()])
            .collect()
    };
    let t = ring(&circle(40.0), &circle(25.0), 2.0);
    let (big, small) = (40f64, 25f64);
    // Both ends are on the outside: each leaves the hole's circle on a tangent.
    let tangent = (big * big - small * small).sqrt();
    let mm = 2.0 * tangent + small * (std::f64::consts::PI - 2.0 * (small / big).acos());
    let m = check("ring", &t, [-40.0, 0.0, 1.0], 2.0, (mm, mm / 2.0));
    assert!(dist(m.last[0].at, [40.0, 0.0, 1.0]) < 3.0, "{:?}", m.last);
    let [w] = m.weld_lines.as_slice() else {
        panic!("{:?}", m.weld_lines);
    };
    println!("{w:?}");
    assert!(w.inside && w.hole[0].hypot(w.hole[1]) < 0.5, "{w:?}");
    assert!((w.hole_mm - 50.0).abs() < 1.5, "{w:?}");
    // From the hole's edge to the outside, on the side away from the gate.
    let at = |p: P, x: f64| (p[0] - x).abs() < 1.5 && p[1].abs() < 1.5;
    assert!(at(w.from, 25.0) && at(w.to, 40.0), "{w:?}");
}

/// A tube, 24 mm outside and 20 mm inside, 100 mm long: over the unrolled wall to the far side of the
/// other end, on tangents of the bore as in the ring.
#[test]
fn a_tube_is_followed_along_and_round_its_bore() {
    let circle = |r: f64| -> Vec<P> {
        (0..45)
            .map(|k| (f64::from(k) * 8.0).to_radians())
            .map(|a| [r * a.cos(), r * a.sin()])
            .collect()
    };
    let t = ring(&circle(12.0), &circle(10.0), 100.0);
    let (big, small) = (12f64, 10f64);
    let tangent = (big * big - small * small).sqrt();
    let round = 2.0 * tangent + small * (std::f64::consts::PI - 2.0 * (small / big).acos());
    let mm = round.hypot(100.0);
    let start = std::time::Instant::now();
    check("tube", &t, [12.0, 0.0, 0.0], 2.0, (mm, mm / 2.0));
    println!("tube, both: {} ms", start.elapsed().as_millis());
}

/// 50 mm of a 4 mm wall, then 50 mm of a 2 mm wall: 50/4 + 50/2, not 100/4 or 100/2.
#[test]
fn a_thin_wall_costs_more_and_the_pieces_are_added() {
    // The side view, with X along the way, as a body 10 mm wide that lies on its side.
    let out = [
        [0.0, 0.0],
        [50.0, 0.0],
        [100.0, 0.0],
        [100.0, 2.0],
        [50.0, 2.0],
        [50.0, 4.0],
        [0.0, 4.0],
    ];
    let tops = [[0, 1, 4], [0, 4, 5], [0, 5, 6], [1, 2, 3], [1, 3, 4]];
    let t = prism(&out, &tops, 10.0);
    let mm = (100f64.powi(2) + 5f64.powi(2) + 1.0).sqrt();
    let ratio = mm / 100.0 * (50.0 / 4.0 + 50.0 / 2.0);
    let m = check("step", &t, [0.0, 1.0, 5.0], 2.0, (mm, ratio));
    assert!(m.last.iter().all(|p| p.at[0] == 100.0), "{:?}", m.last);
}

/// A plate 100 x 40 x 2 mm with a rib 2 mm thick and 10 mm high along its middle. At the root of the
/// rib fits a ball that touches the bottom and both inner edges: 1 + (2 - r)^2 = r^2, r = 1.25 mm.
/// The least sum runs along the root and leaves it at a slant for the corner.
#[test]
fn the_root_of_a_rib_is_as_thick_as_the_ball_that_fits_there() {
    let out = [
        [0.0, 0.0],
        [19.0, 0.0],
        [21.0, 0.0],
        [40.0, 0.0],
        [40.0, 2.0],
        [21.0, 2.0],
        [21.0, 12.0],
        [19.0, 12.0],
        [19.0, 2.0],
        [0.0, 2.0],
    ];
    let tops = [
        [0, 1, 8],
        [0, 8, 9],
        [1, 2, 5],
        [1, 5, 8],
        [2, 3, 4],
        [2, 4, 5],
        [8, 5, 6],
        [8, 6, 7],
    ];
    let t = prism(&out, &tops, 100.0);
    let slant = (1.0 / 2f64.powi(2) - 1.0 / 2.5f64.powi(2)).sqrt();
    let by_hand = 100.0 / 2.5 + 19.0 * slant;
    for (how, body, gate) in [
        ("rib", t.clone(), [20.0, 1.0, 0.0]),
        (
            "rib turned",
            t.iter().map(|t| t.map(turned)).collect(),
            turned([20.0, 1.0, 0.0]),
        ),
    ] {
        let m = melt(&body, gate, 2.0, UP).expect(how);
        near(how, m.last[0].ratio, by_hand);
    }
}

#[test]
fn a_part_that_the_method_cannot_read_is_named() {
    let t = plate(100.0, 40.0, 2.0);
    let gate = [0.0, 20.0, 1.0];
    let miss = |t: &[Tri], g, wall| melt(t, g, wall, UP).err();
    assert_eq!(miss(&t, [0.0, 60.0, 1.0], 2.0), Some(Miss::Gate));
    assert_eq!(miss(&[], gate, 2.0), Some(Miss::Mesh));
    // Without its top the plate is open.
    let open: Vec<Tri> = t
        .iter()
        .filter(|t| t.iter().any(|p| p[2] == 0.0))
        .copied()
        .collect();
    assert_eq!(miss(&open, gate, 2.0), Some(Miss::Mesh));
    // A second body that the melt does not reach.
    let mut two = t.clone();
    two.extend(t.iter().map(|t| t.map(|p| [p[0], p[1] + 50.0, p[2]])));
    assert_eq!(miss(&two, gate, 2.0), Some(Miss::Thin));
}
