//! Tests of the pull axis ([`super`]). Provenance: our own test parts.

use super::*;
use machinability::geom::Tri;

/// A face through the points of a quad.
fn quad(face: usize, q: [V; 4]) -> [Tri; 2] {
    let tri = |a: V, b: V, c: V| {
        let n = cross(sub(b, a), sub(c, a));
        let area = len(n) / 2.0;
        Tri {
            a,
            b,
            c,
            n: unit(n),
            face,
            area,
        }
    };
    [tri(q[0], q[1], q[2]), tri(q[0], q[2], q[3])]
}

/// A tube wall about `c` from z 0 to 40, tapered, in 48 flats, as face `face`.
fn wall(face: usize, c: [f64; 2], r: f64) -> Vec<Tri> {
    let at = |k: usize, r: f64, z: f64| {
        let (s, x) = (k as f64 * std::f64::consts::TAU / 48.0).sin_cos();
        [c[0] + r * x, c[1] + r * s, z]
    };
    let flat = |k| {
        [
            at(k, r, 0.0),
            at(k + 1, r, 0.0),
            at(k + 1, r + 2.0, 40.0),
            at(k, r + 2.0, 40.0),
        ]
    };
    (0..48).flat_map(|k| quad(face, flat(k))).collect()
}

fn axis(tris: Vec<Tri>) -> V {
    let mesh = Mesh {
        tris,
        ..Mesh::default()
    };
    Axis::of(&mesh, [0.0, 0.0, 1.0]).at
}

#[test]
fn a_handle_and_a_small_boss_do_not_move_the_axis_of_a_cup() {
    let mut tris = wall(0, [5.0, -3.0], 25.0);
    tris.extend(wall(1, [15.0, 0.0], 3.0));
    let handle = [
        [28.0, 0.0, 5.0],
        [60.0, 0.0, 5.0],
        [60.0, 0.0, 35.0],
        [28.0, 0.0, 35.0],
    ];
    tris.extend(quad(2, handle));
    let at = axis(tris);
    assert!(
        (at[0] - 5.0).abs() < 1e-6 && (at[1] + 3.0).abs() < 1e-6,
        "{at:?}"
    );
}

#[test]
fn without_a_turned_face_round_it_the_axis_is_the_middle_of_the_surface() {
    let plate = [
        [0.0, 0.0, 0.0],
        [40.0, 0.0, 0.0],
        [40.0, 20.0, 0.0],
        [0.0, 20.0, 0.0],
    ];
    let at = axis(quad(0, plate).to_vec());
    assert!(
        (at[0] - 20.0).abs() < 1e-9 && (at[1] - 10.0).abs() < 1e-9,
        "{at:?}"
    );
}

fn empty() -> Brep {
    Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    }
}

/// Four arms of 8 mm about Z, evenly spaced, arm `low` with its top 0.15 mm lower: the part
/// of CamCraftLabs#1342, at each position of the low arm.
fn four_arms(low: usize) -> Brep {
    use crate::ribbed_plate::{add_moved, prism, turned};
    let mut part = empty();
    for k in 0..4usize {
        let t = if k == low { 2.25 } else { 2.4 };
        let outline = [
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, t],
            [2.4, t],
            [2.0, 2.0],
            [0.0, 2.0],
        ];
        let mut arm = empty();
        add_moved(
            &mut arm,
            &prism(&outline.map(|p| (p, 0.0)), 8.0),
            [20.0, 0.0, 0.0],
        );
        add_moved(
            &mut part,
            &turned(&arm, 90.0 * k as f64, 0.0),
            [0.0, 0.0, 0.0],
        );
    }
    part
}

/// The middle of the surface moves when one arm is low (CamCraftLabs#1342), and the middles of
/// the faces that repeat about the axis put the axis back where the repeats are.
#[test]
fn a_low_arm_does_not_move_the_axis_of_a_part_without_a_round_face() {
    for low in 0..4usize {
        let part = four_arms(low);
        let mesh = Mesh::from_brep(&part);
        let axis = Axis::of(&mesh, [0.0, 0.0, 1.0]);
        let off = axis.at[0].hypot(axis.at[1]);
        assert!(
            off > 0.05,
            "arm {low}: the middle is not moved: {:?}",
            axis.at
        );
        let steady = axis.steady(&part, &mesh);
        let moved = steady.at[0].hypot(steady.at[1]);
        assert!(moved < 1e-6, "arm {low}: {steady:?}");
    }
}

/// A part whose faces do not repeat keeps the middle of its surface: there is no ring to place
/// the axis better.
#[test]
fn a_part_without_repeats_keeps_the_middle_of_its_surface() {
    let plate = crate::ribbed_plate::prism(
        &[
            ([0.0, 0.0], 0.0),
            ([40.0, 0.0], 0.0),
            ([40.0, 20.0], 0.0),
            ([0.0, 20.0], 0.0),
        ],
        5.0,
    );
    let mesh = Mesh::from_brep(&plate);
    let axis = Axis::of(&mesh, [0.0, 0.0, 1.0]);
    let middle = axis.at;
    let steady = axis.steady(&plate, &mesh);
    assert_eq!(steady.at, middle, "{steady:?} vs the middle {middle:?}");
}

/// The axis of the part as the wall rule uses it, along Z.
fn steady(part: &Brep) -> V {
    let mesh = Mesh::from_brep(part);
    Axis::of(&mesh, [0.0, 0.0, 1.0]).steady(part, &mesh).at
}

/// The same part with its faces listed from the face `first` on.
fn from_face(part: &Brep, first: usize) -> Brep {
    let n = part.faces.len();
    let mut out = part.clone();
    out.faces.rotate_left(first);
    for (id, f) in out.faces.iter_mut().enumerate() {
        f.id = id;
    }
    for f in out.edges.iter_mut().flat_map(|e| &mut e.faces) {
        *f = (*f + n - first) % n;
    }
    out
}

/// A plate of the outline `corners` in X and Y, from z 0 to -`high`.
fn plate(corners: &[[f64; 2]], high: f64) -> Brep {
    let corners: Vec<_> = corners.iter().map(|p| (*p, 0.0)).collect();
    crate::ribbed_plate::turned(&crate::ribbed_plate::prism(&corners, high), 0.0, 90.0)
}

/// Four arms, 16 mm wide, about Z; each ramp starts `out` mm further along its arm.
fn four_wide_arms(out: [f64; 4]) -> Brep {
    use crate::ribbed_plate::{add_moved, prism, turned};
    let mut part = empty();
    for (k, out) in out.iter().enumerate() {
        let outline = [
            [30.0, 0.0],
            [49.0, 0.0],
            [49.0, 3.0],
            [37.0 + out, 3.0],
            [36.0 + out, 2.0],
            [30.0, 2.0],
        ];
        let mut arm = empty();
        let one = prism(&outline.map(|p| (p, 0.0)), 16.0);
        add_moved(&mut arm, &one, [0.0, 8.0, 0.0]);
        add_moved(&mut part, &turned(&arm, 90.0 * k as f64, 0.0), [0.0; 3]);
    }
    part
}

/// The four sides of a nearly square block are a ring, though they are not equally far from its
/// middle. The first of them was taken as exact, and the axis of a 24.4 x 24 mm block went 0.05 mm
/// off, to another side for each first face (review of CamCraftLabs#1410).
#[test]
fn a_nearly_square_hub_does_not_move_the_axis_whatever_its_first_face() {
    for (x, y) in [(12.2, 12.0), (12.1, 12.0), (25.45, 25.0), (25.0, 25.45)] {
        let hub = plate(&[[-x, -y], [x, -y], [x, y], [-x, y]], 2.0);
        for first in 0..hub.faces.len() {
            let at = steady(&from_face(&hub, first));
            assert!(at[0].hypot(at[1]) < 1e-6, "{x} x {y}, face {first}: {at:?}");
        }
    }
}

/// A six-sided post 0.2 mm beside the axis is a true ring about its own middle, with more faces
/// than each ring of the arms. The arms have more surface, so they place the axis.
#[test]
fn a_small_post_beside_the_axis_does_not_place_it() {
    let corner = |k: usize| {
        let (s, c) = (k as f64 * TAU / 6.0).sin_cos();
        [0.2 + 6.0 * c, 6.0 * s]
    };
    let post = plate(&(0..6).map(corner).collect::<Vec<_>>(), 2.0);
    for low in 0..4 {
        let mut part = four_arms(low);
        crate::ribbed_plate::add_moved(&mut part, &post, [0.0, 0.0, 2.0]);
        let at = steady(&part);
        assert!(at[0].hypot(at[1]) < 1e-6, "arm {low}: {at:?}");
    }
}

/// One ramp starts 0.5 mm further out. The ring of the ramps is then a little off, and the rings of
/// the other faces turn about Z: those have more surface together, in every order of the faces.
#[test]
fn a_ring_that_is_a_little_off_does_not_place_the_axis_in_any_order_of_the_faces() {
    for late in 0..4 {
        let mut out = [0.0; 4];
        out[late] = 0.5;
        let part = four_wide_arms(out);
        for first in 0..part.faces.len() {
            let at = steady(&from_face(&part, first));
            let off = at[0].hypot(at[1]);
            assert!(off < 1e-6, "arm {late}, face {first}: {at:?}");
        }
    }
}
