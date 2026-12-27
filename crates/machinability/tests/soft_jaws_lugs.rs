//! The grip of the soft jaws on a plate with a lug on each of its two long sides
//! (CamCraftLabs#1294): both jaws touch the part at the same place along the jaws, and the height
//! and the length that the reply names belong together. How a modeller splits a flat side into
//! faces changes nothing.

#[path = "common/shapes.rs"]
mod shapes;

use machinability::Settings;
use machinability::brep::Brep;
use machinability::jaws::{self, JawType, Jaws, Refusal, Sizes};
use machinability::plan::{Hold, Setup};
use shapes::{P, Shape, Z, band, down, rect, up, walls};

/// How the flat side of the plate with the flush lug on it is stored.
#[derive(Debug, Clone, Copy)]
enum Side {
    /// The edge of the plate is one face, and the wall of the lug above it another.
    Split,
    /// One L-shaped face.
    One,
    /// The wall of the lug goes down to the bottom; the rest of the edge is a second face.
    Down,
}
const SIDES: [Side; 3] = [Side::Split, Side::One, Side::Down];

/// The top of the lugs.
const TOP: f64 = 17.0;

fn corners(x0: f64, x1: f64, y0: f64, y1: f64) -> [P; 4] {
    [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

/// A plate 120 by 80 and `h` thick, with a lug 20 square and up to [`TOP`] at the start of the
/// side y = 0, and the same lug from `at` on along the side y = 80.
fn lugged(h: f64, at: f64, side: Side) -> Brep {
    let mut s = Shape::default();
    s.plane(
        [0.0, 0.0, -1.0],
        vec![down(&corners(0.0, 120.0, 0.0, 80.0), 0.0)],
    );
    let strips = [
        [20.0, 120.0, 0.0, 20.0],
        [0.0, 120.0, 20.0, 60.0],
        [0.0, at, 60.0, 80.0],
        [at + 20.0, 120.0, 60.0, 80.0],
    ];
    let left = strips.iter().filter(|r| r[1] > r[0]);
    let top = left.map(|r| up(&corners(r[0], r[1], r[2], r[3]), h));
    s.plane(Z, top.collect());
    let normals = [
        [0.0, -1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [-1.0, 0.0, 0.0],
    ];
    // Side `k` of a rectangle, from `z0` to `z1`.
    let wall = |r: [P; 4], k: usize, z0: f64, z1: f64| {
        let line = [r[k], r[(k + 1) % 4]];
        band(&line, &line, z0, z1)
    };
    for (k, x) in [(0, 0.0), (2, at)] {
        let row = |x0: f64, x1: f64| {
            corners(
                x0,
                x1,
                if k == 0 { 0.0 } else { 60.0 },
                if k == 0 { 20.0 } else { 80.0 },
            )
        };
        let lug = row(x, x + 20.0);
        let edge = wall(row(0.0, 120.0), k, 0.0, h);
        let flush = wall(lug, k, h, TOP);
        match side {
            Side::Split => {
                s.plane(normals[k], edge);
                s.plane(normals[k], flush);
            }
            Side::One => s.plane(normals[k], [edge, flush].concat()),
            Side::Down => {
                s.plane(normals[k], wall(lug, k, 0.0, TOP));
                let rest = [[0.0, x], [x + 20.0, 120.0]];
                let rest = rest.iter().filter(|r| r[1] > r[0]);
                let rest = rest.flat_map(|r| wall(row(r[0], r[1]), k, 0.0, h));
                s.plane(normals[k], rest.collect());
            }
        }
        for other in (0..4).filter(|o| *o != k) {
            s.plane(normals[other], wall(lug, other, h, TOP));
        }
        s.plane(Z, vec![up(&lug, TOP)]);
    }
    for k in [1, 3] {
        s.plane(normals[k], wall(corners(0.0, 120.0, 0.0, 80.0), k, 0.0, h));
    }
    s.done()
}

fn place(b: &Brep) -> Result<Jaws, Refusal> {
    let setup = Setup {
        side: "here".into(),
        direction: Z,
        faces: vec![],
        hold: Hold::None,
    };
    let sizes = Sizes::load().expect("the 4 in jaw sizes");
    let s = Settings::default();
    jaws::place(b, (&setup, &[]), JawType::Soft, &s, &sizes)
}

fn refused_at(b: &Brep, shared: f64, what: &str) {
    match place(b) {
        Ok(j) => panic!("{what}: {} high, {} long", j.grip_height, j.grip_length),
        Err(Refusal::LowGrip { grip, min }) => {
            assert!((grip - shared).abs() < 1e-3, "{what}: {grip}");
            assert!((min - Settings::default().min_grip).abs() < 1e-9, "{min}");
        }
        Err(e) => panic!("{what}: {e:?}"),
    }
}

fn held(b: &Brep, (height, length): (f64, f64), what: &str) {
    let j = place(b).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let (h, l) = (j.grip_height, j.grip_length);
    assert!((h - height).abs() < 1e-3, "{what}: {h} high, {l} long");
    assert!((l - length).abs() < 1e-3, "{what}: {h} high, {l} long");
    assert!(jaws::overlap(b, &j).is_none(), "{what}: the jaws clear it");
}

#[test]
fn lugs_at_different_places_do_not_count() {
    for side in SIDES {
        let what = format!("{side:?}");
        // 2 mm are shared at every place, less than the grip of the settings.
        refused_at(&lugged(2.0, 100.0, side), 2.0, &what);
        // A thicker plate is held by its edge, over the whole width of the jaws.
        held(&lugged(4.0, 100.0, side), (4.0, 101.6), &what);
    }
}

#[test]
fn lugs_at_the_same_place_count_over_their_own_length() {
    for side in SIDES {
        let what = format!("{side:?}");
        held(&lugged(2.0, 0.0, side), (17.0, 20.0), &what);
    }
}

#[test]
fn lugs_that_pass_each_other_count_over_the_length_they_share() {
    for side in SIDES {
        let what = format!("{side:?}");
        // 1 mm of length is less than the grip of the settings; 5 mm are enough.
        refused_at(&lugged(2.0, 19.0, side), 2.0, &what);
        held(&lugged(2.0, 15.0, side), (17.0, 5.0), &what);
    }
}

#[test]
fn sides_that_lean_count_with_their_whole_height() {
    // Each long side leans in by 3 mm over 20 mm of height: the block is milled to it.
    let (low, high) = (rect(60.0, 40.0), rect(60.0, 34.0));
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&low, 0.0)]);
    walls(&mut s, &low, &high, 0.0, 20.0);
    s.plane(Z, vec![up(&high, 20.0)]);
    held(&s.done(), (20.0, 60.0), "leaning sides");
}
