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

/// A plate with a slot across it: the two halves count together, and the jaws stay in the middle
/// of the plate. A slot out of the middle moves them no more.
#[test]
fn a_gap_does_not_push_the_jaws_to_one_end() {
    for (a, b, long) in [(76.0, 84.0, 92.0), (50.0, 60.0, 90.0), (50.0, 110.0, 40.0)] {
        let half = |out, x: [f64; 2]| quad(out, x, [0.0, 12.0], 0.0);
        let one = [half(true, [0.0, a]), half(true, [b, 160.0])];
        let other = quad(false, [0.0, 160.0], [0.0, 12.0], 0.0);
        let c = touch(&[&one[0], &one[1]], &[&other]).expect("a contact");
        near(&c, [12.0, long, 80.0, 12.0]);
    }
}

/// Two pairs of lugs at the ends of a long plate, out of reach of jaws in the middle: the jaws go
/// to one of them.
#[test]
fn the_jaws_go_where_there_is_something_to_hold() {
    let lug = |out, x: f64| quad(out, [x, x + 20.0], [0.0, 12.0], 0.0);
    let one = [lug(true, 0.0), lug(true, 200.0)];
    let other = [lug(false, 0.0), lug(false, 200.0)];
    let c = touch(&[&one[0], &one[1]], &[&other[0], &other[1]]).expect("a contact");
    let [h, l, m, t] = [c.height, c.length, c.middle, c.top];
    assert!(
        (h - 12.0).abs() < 1e-3 && (l - 20.0).abs() < 1e-3,
        "{h} {l}"
    );
    let ends = [m - 50.0, m + 50.0];
    let on = |x: f64| ends[0] < x + 1e-3 && ends[1] > x + 20.0 - 1e-3;
    assert!(on(0.0) != on(200.0) && (t - 12.0).abs() < 1e-3, "{m} {t}");
}

/// The tips of two teeth: together shorter than the grip, but apart and high, so they hold. One
/// tip alone does not, and neither do two that touch next to nothing.
#[test]
fn the_tips_of_teeth_count_together() {
    let tips = |wide: f64, at: &[f64]| {
        let tip = |out| move |x: &f64| quad(out, [*x, x + wide], [0.0, 15.0], 0.0);
        let one: Vec<Face> = at.iter().map(tip(true)).collect();
        let other: Vec<Face> = at.iter().map(tip(false)).collect();
        let (one, other): (Vec<&Face>, Vec<&Face>) = (one.iter().collect(), other.iter().collect());
        touch(&one, &other)
    };
    let c = tips(1.4, &[0.0, 6.0]).expect("a contact");
    near(&c, [15.0, 2.8, 3.7, 15.0]);
    assert_eq!(tips(1.4, &[0.0]).err(), Some(0.0));
    let least = tips(0.05, &[0.0, 6.0]).expect_err("no contact");
    assert!(least > 0.0 && least < 3.0, "{least}");
}

/// A band that climbs from a low stretch to a high one within a piece of the length: at its middle
/// both sides share nothing, so the two stretches are not one contact without a gap.
#[test]
fn what_ends_within_a_piece_does_not_count() {
    let low = quad(true, [0.0, 4.875], [0.0, 4.0], 0.0);
    let climb = [[4.875, 0.0], [4.875, 4.0], [5.125, 12.0], [5.125, 8.0]];
    let climb = face(&climb.map(|[x, z]| [x, 0.0, z]));
    let high = quad(true, [5.125, 10.0], [8.0, 12.0], 0.0);
    let others = [[0.0, 4.0], [8.0, 12.0]].map(|z| quad(false, [0.0, 10.0], z, 0.0));
    let c = touch(&[&low, &climb, &high], &[&others[0], &others[1]]).expect("a contact");
    near(&c, [4.0, 9.75, 5.0, 12.0]);
}
