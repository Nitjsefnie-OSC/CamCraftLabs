//! `soft_contact` on sides given as polygons of the plane square to the jaws.

use super::{Contact, Reach, shared};
use crate::brep::Face;

const AXES: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// A convex polygon of x, y, z, counterclockwise seen from outside.
fn face(p: &[[f64; 3]]) -> Face {
    Face {
        id: 0,
        kind: "plane".into(),
        area: 0.0,
        normal: [0.0; 3],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        triangles: (2..p.len()).map(|i| [0, i - 1, i]).collect(),
        vertices: p.to_vec(),
    }
}

/// A rectangle that faces +y (`out`) or -y, and leans by `lean` from its foot to its top.
fn quad(out: bool, [x0, x1]: [f64; 2], [z0, z1]: [f64; 2], lean: f64) -> Face {
    let mut p = [[x0, 0.0, z0], [x1, 0.0, z0], [x1, lean, z1], [x0, lean, z1]];
    if out {
        p.reverse();
    }
    face(&p)
}

fn touch(one: &[&Face], other: &[&Face]) -> Result<Contact, f64> {
    let jaws = Reach {
        ceiling: 40.0,
        wide: 100.0,
        min: 3.0,
    };
    shared(one, other, AXES, &jaws)
}

fn near(c: &Contact, want: [f64; 4]) {
    let got = [c.height, c.length, c.middle, c.top];
    let same = got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-3);
    assert!(same, "{got:?}, not {want:?}");
}

/// A gap in one side does not count as height, and what is higher than the jaws neither.
#[test]
fn only_what_both_sides_have_counts() {
    let one = quad(true, [0.0, 50.0], [0.0, 60.0], 0.0);
    let (low, high) = (
        quad(false, [0.0, 50.0], [0.0, 5.0], 0.0),
        quad(false, [0.0, 50.0], [15.0, 60.0], 0.0),
    );
    let c = touch(&[&one], &[&low, &high]).expect("a contact");
    near(&c, [30.0, 50.0, 25.0, 40.0]);
}

/// Sides at different heights share nothing.
#[test]
fn sides_with_no_common_height_touch_nothing() {
    let one = quad(true, [0.0, 80.0], [0.0, 2.0], 0.0);
    let other = quad(false, [0.0, 80.0], [5.0, 20.0], 0.0);
    assert_eq!(touch(&[&one], &[&other]).err(), Some(0.0));
}

/// The block is milled to a side that leans, so its whole height counts.
#[test]
fn a_leaning_side_counts_as_high_as_it_stands() {
    let one = quad(true, [0.0, 60.0], [0.0, 30.0], -8.0);
    let other = quad(false, [0.0, 60.0], [0.0, 30.0], 8.0);
    let c = touch(&[&one], &[&other]).expect("a contact");
    near(&c, [30.0, 60.0, 30.0, 30.0]);
}

/// What looks away from the jaw is not touched by it.
#[test]
fn the_back_of_a_side_does_not_count() {
    let one = quad(true, [0.0, 60.0], [0.0, 4.0], 0.0);
    let back = quad(false, [0.0, 60.0], [4.0, 30.0], 0.0);
    let other = quad(false, [0.0, 60.0], [0.0, 30.0], 0.0);
    let c = touch(&[&one, &back], &[&other]).expect("a contact");
    near(&c, [4.0, 60.0, 30.0, 4.0]);
}

/// A side with a slanted top: the height falls from 30 to 0 over 60 mm, and the height times the
/// length is largest at half of each.
#[test]
fn the_height_and_the_length_belong_together() {
    let one = face(&[[60.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 30.0]]);
    let other = quad(false, [0.0, 60.0], [0.0, 30.0], 0.0);
    let c = touch(&[&one], &[&other]).expect("a contact");
    near(&c, [15.0, 30.0, 15.0, 30.0]);
}

/// The jaws stand level with the top of what lies between their ends, not of the whole part.
#[test]
fn a_part_longer_than_the_jaws_counts_between_their_ends() {
    let edge = |out| quad(out, [0.0, 200.0], [0.0, 6.0], 0.0);
    let lug = |out| quad(out, [0.0, 10.0], [6.0, 17.0], 0.0);
    let (a, b, c, d) = (edge(true), lug(true), edge(false), lug(false));
    let c = touch(&[&a, &b], &[&c, &d]).expect("a contact");
    near(&c, [6.0, 100.0, 100.0, 6.0]);
}
