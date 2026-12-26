//! One wall step on equal arms is one row, whatever else on the part turns about the same axis: a
//! nearly square hub, arms whose sides line up as a ring of twice as many faces, a small post
//! beside the axis, or the faces in another order (CamCraftLabs#1342, review of CamCraftLabs#1410).
//! Provenance: our own test parts.

use machinability::brep::Brep;
use mold::Settings;

#[path = "support/ribbed_plate.rs"]
#[allow(dead_code)]
mod ribbed_plate;
use ribbed_plate::{add_moved, prism, turned};

fn empty() -> Brep {
    Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    }
}

/// A plate of the outline `corners` in X and Y, from z 0 to `high`, moved by `by` in X.
fn plate(corners: &[[f64; 2]], high: f64, by: f64) -> Brep {
    let corners: Vec<_> = corners.iter().map(|p| (*p, 0.0)).collect();
    let mut out = empty();
    // The prism runs from 0 to -`high` in Y, and the tip of 90 degrees turns that to Z.
    let up = turned(&prism(&corners, high), 0.0, 90.0);
    add_moved(&mut out, &up, [by, 0.0, high]);
    out
}

/// A box of `x` by `y` mm about Z, `high` mm high.
fn block(x: f64, y: f64, high: f64) -> Brep {
    let (x, y) = (x / 2.0, y / 2.0);
    plate(&[[-x, -y], [x, -y], [x, y], [-x, y]], high, 0.0)
}

/// A plate of `n` equal sides, `inner` mm from its middle to each side, its middle at `by` in X. One
/// side looks along X.
fn sided(n: usize, inner: f64, high: f64, by: f64) -> Brep {
    let step = std::f64::consts::TAU / n as f64;
    let r = inner / (step / 2.0).cos();
    let corner = |k: usize| {
        let (s, c) = ((k as f64 - 0.5) * step).sin_cos();
        [r * c, r * s]
    };
    plate(&(0..n).map(corner).collect::<Vec<_>>(), high, by)
}

/// An arm along X from `start`: `flat` mm of a `wall` mm wall, a ramp of `ramp` mm up `height`, and
/// a shelf. It is `long` mm in all and `width` mm wide, the same on both sides of X.
#[derive(Clone, Copy)]
struct Arm {
    start: f64,
    width: f64,
    wall: f64,
    flat: f64,
    ramp: f64,
    height: f64,
    long: f64,
}

impl Arm {
    fn part(&self) -> Brep {
        let top = self.wall + self.height;
        let corners = [
            [0.0, 0.0],
            [self.long, 0.0],
            [self.long, top],
            [self.flat + self.ramp, top],
            [self.flat, self.wall],
            [0.0, self.wall],
        ];
        let mut out = empty();
        let arm = prism(&corners.map(|p| (p, 0.0)), self.width);
        add_moved(&mut out, &arm, [self.start, self.width / 2.0, 0.0]);
        out
    }
}

/// The arms evenly spaced about Z, after the bodies `hubs`.
fn part_of(hubs: &[Brep], arms: &[Arm]) -> Brep {
    let mut part = empty();
    for hub in hubs {
        add_moved(&mut part, hub, [0.0; 3]);
    }
    for (k, arm) in arms.iter().enumerate() {
        let turn = 360.0 / arms.len() as f64 * k as f64;
        add_moved(&mut part, &turned(&arm.part(), turn, 0.0), [0.0; 3]);
    }
    part
}

/// The same part with its faces listed from the face `first` on.
fn from_face(part: &Brep, first: usize) -> Brep {
    let n = part.faces.len();
    let mut out = part.clone();
    out.faces.rotate_left(first);
    for (id, f) in out.faces.iter_mut().enumerate() {
        f.id = id;
    }
    for e in &mut out.edges {
        for f in &mut e.faces {
            *f = (*f + n - first) % n;
        }
    }
    out
}

/// The text of each MOLD-WALL-UNIFORM row.
fn rows(part: &Brep) -> Vec<String> {
    let c = mold::check("arms", part, &Settings::default()).expect("the part checks");
    let all = c.report.findings.iter();
    all.filter(|f| f.rule_id == "MOLD-WALL-UNIFORM")
        .map(|f| f.what.clone())
        .collect()
}

/// An arm 10 mm long of a 2 mm wall with a 0.40 mm step over a 0.4 mm ramp.
fn small(start: f64, width: f64) -> Arm {
    Arm {
        start,
        width,
        wall: 2.0,
        flat: 2.0,
        ramp: 0.4,
        height: 0.4,
        long: 10.0,
    }
}

/// The part gives one row, with the step at all `n` arms, whatever face the file lists first of the
/// `firsts`.
fn one_row(part: &Brep, n: usize, firsts: &[usize], what: &str) {
    for &first in firsts {
        let rows = rows(&from_face(part, first));
        assert_eq!(rows.len(), 1, "{what}, face {first}: {rows:#?}");
        let turn = 360.0 / n as f64;
        let places = format!("found at {n} places, every {turn:.1} degrees");
        assert!(rows[0].contains(&places), "{what}, face {first}: {rows:#?}");
    }
}

/// The four sides of a nearly square hub are a ring, and it moved the axis of equal arms by up to
/// 0.11 mm: one step gave two rows, each at three places.
#[test]
fn a_nearly_square_hub_leaves_one_row() {
    let parts = [
        (3, 14.0, 20.0, [24.2, 24.0]),
        (3, 14.0, 20.0, [24.4, 24.0]),
        (3, 8.0, 36.0, [50.0, 50.9]),
        (3, 8.0, 36.0, [50.9, 50.0]),
        (4, 8.0, 36.0, [50.0, 50.9]),
    ];
    for (n, width, start, [x, y]) in parts {
        let part = part_of(&[block(x, y, 2.0)], &vec![small(start, width); n]);
        let what = format!("{n} arms of {width} mm, hub {x} x {y}");
        one_row(&part, n, &[0, 3, 6], &what);
    }
}

/// The two sides of six equal arms nearly line up as one ring of twelve, which is not evenly
/// spaced. That ring moved the axis, and the step gave a second row "at 3 places".
#[test]
fn arms_whose_sides_line_up_leave_one_row() {
    for (wall, ramp, height, width) in [
        (3.0, 1.0, 1.5, 15.8),
        (2.0, 0.4, 0.5, 15.6),
        (2.0, 0.5, 1.0, 15.7),
        (2.0, 0.8, 0.8, 16.6),
    ] {
        let arm = Arm {
            start: 20.0,
            width,
            wall,
            flat: 6.0,
            ramp,
            height,
            long: 18.0 + ramp,
        };
        let part = part_of(&[sided(6, 20.0, wall, 0.0)], &[arm; 6]);
        // The hub is 8 faces; the arms start at each of their sides in turn.
        let what = format!("arms of {width} mm, {height} mm on {wall} mm");
        one_row(&part, 6, &[8, 9, 11, 14], &what);
    }
}

/// A small post beside the axis has more sides than there are arms, and it took the axis with it.
/// The high post has more surface than each ring of the arms, but not than all of them.
#[test]
fn a_small_post_beside_the_axis_leaves_one_row() {
    for (n, width, sides, inner, high, by) in [
        (4, 14.0, 6, 6.0, 2.0, 0.2),
        (3, 8.0, 6, 3.0, 2.0, 0.1),
        (3, 8.0, 6, 6.0, 10.0, 0.1),
        (3, 8.0, 12, 6.0, 10.0, 0.1),
    ] {
        let post = sided(sides, inner, high, by);
        let part = part_of(&[post], &vec![small(20.0, width); n]);
        let what = format!("{n} arms of {width} mm, post of {sides} sides, {high} mm high");
        one_row(&part, n, &[0, sides + 2], &what);
    }
}
