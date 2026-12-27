//! `soft_tips` on tips given as rectangles of the plane square to the jaws: what is held, and what
//! stays refused.

use super::between;
use crate::brep::Face;
use crate::soft_contact::{Contact, Reach, shared};

const AXES: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// A rectangle from `x[0]` to `x[1]` and `z[0]` to `z[1]` that faces +y (`out`) or -y.
fn tip(out: bool, x: [f64; 2], z: [f64; 2]) -> Face {
    let mut p = vec![
        [x[0], 0.0, z[0]],
        [x[1], 0.0, z[0]],
        [x[1], 0.0, z[1]],
        [x[0], 0.0, z[1]],
    ];
    if out {
        p.reverse();
    }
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
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        vertices: p,
    }
}

type Rect = ([f64; 2], [f64; 2]);

fn hold(one: &[Rect], other: &[Rect]) -> Result<Contact, f64> {
    let jaws = Reach {
        ceiling: 40.0,
        wide: 100.0,
        min: 3.0,
    };
    let side =
        |out, side: &[Rect]| -> Vec<Face> { side.iter().map(|(x, z)| tip(out, *x, *z)).collect() };
    let (one, other) = (side(true, one), side(false, other));
    let (one, other): (Vec<&Face>, Vec<&Face>) = (one.iter().collect(), other.iter().collect());
    // Nothing here lies opposite: only the tips can hold it.
    assert!(shared(&one, &other, AXES, &jaws).is_err());
    between(&one, &other, AXES, &jaws).map(|(contact, _)| contact)
}

const Z: [f64; 2] = [0.0, 15.0];
const TWO: [Rect; 2] = [([0.0, 2.0], Z), ([10.0, 12.0], Z)];

#[test]
fn a_tip_half_way_between_two_holds() {
    let one = [([5.0, 7.0], Z)];
    for c in [hold(&one, &TWO), hold(&TWO, &one)] {
        let c = c.expect("held");
        let got = [c.height, c.length, c.middle, c.top];
        let same = got.iter().zip([15.0, 2.0, 6.0, 15.0]);
        assert!(same.clone().all(|(a, b)| (a - b).abs() < 1e-6), "{got:?}");
    }
}

/// The height is what all three have, and too little of it is named as such.
#[test]
fn the_three_tips_share_one_band_of_heights() {
    let c = hold(&[([5.0, 7.0], [5.0, 30.0])], &TWO).expect("held");
    assert!((c.height - 10.0).abs() < 1e-6 && (c.top - 15.0).abs() < 1e-6);
    let low = hold(&[([5.0, 7.0], [13.0, 30.0])], &TWO).expect_err("2 mm high");
    assert!((low - 2.0 * 2.0 / 2.998).abs() < 1e-3, "{low}");
    assert_eq!(
        hold(&[([5.0, 7.0], [20.0, 30.0])], &TWO).err(),
        Some(0.0),
        "the tip presses above the two: the part would tip over"
    );
    // Narrow tips: 15 mm high, of which the share of 0.3 in 3 mm counts.
    let two = [([0.0, 0.3], Z), ([10.0, 10.3], Z)];
    let thin = hold(&[([5.0, 5.3], Z)], &two).expect_err("0.3 mm wide");
    assert!(thin > 1.4 && thin < 1.6, "{thin}");
}

/// What would turn, or is not the case of one tip against two, stays refused.
#[test]
fn other_places_do_not_hold() {
    for (what, one, other) in [
        ("near one of the two", vec![([2.5, 4.5], Z)], TWO.to_vec()),
        ("beside the two", vec![([14.0, 16.0], Z)], TWO.to_vec()),
        ("one against one", vec![([5.0, 7.0], Z)], vec![TWO[0]]),
        (
            "a plate's long side against one end",
            vec![([4.0, 44.0], Z)],
            vec![TWO[0]],
        ),
        (
            "two against two, turned",
            vec![([4.0, 6.0], Z), ([14.0, 16.0], Z)],
            TWO.to_vec(),
        ),
        (
            "the base of a channel against its two legs",
            vec![([-15.0, 27.0], Z)],
            vec![([-18.0, -16.5], Z), ([28.0, 29.5], Z)],
        ),
        (
            "the two are nearer than the grip",
            vec![([0.85, 1.35], Z)],
            vec![([0.0, 0.5], Z), ([1.7, 2.2], Z)],
        ),
        (
            "wider than the jaws",
            vec![([59.0, 61.0], Z)],
            vec![([0.0, 2.0], Z), ([118.0, 120.0], Z)],
        ),
    ] {
        assert_eq!(hold(&one, &other).err(), Some(0.0), "{what}");
    }
}
