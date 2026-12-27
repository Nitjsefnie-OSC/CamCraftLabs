//! The two sides of a part at places along the soft jaws (CamCraftLabs#1294): the length is cut at
//! the corners of the faces and in small steps, and at each piece this gives the stretches of
//! height that a side has there. `soft_contact` and `soft_tips` read the grip from it.
//! Provenance: our own geometry on the triangles of the faces.

use crate::brep::Face;
use crate::geom::{V, cross, dot, sub};

/// The places along the jaws are at most this far apart (mm), or as far as [`MOST`] places need.
/// The corners of the faces always are places, so upright sides are measured exactly.
const STEP: f64 = 0.25;
const MOST: f64 = 2000.0;
/// Lengths within this (mm) are the same.
pub(crate) const SAME: f64 = 1e-6;

/// The frame of the jaws: `x` along them, `y` towards the first of the two sides, `z` along the
/// tool.
pub(crate) type Axes = [V; 3];

/// A triangle seen along `y`: `x` and `z` of its corners.
pub(crate) type Flat = [[f64; 2]; 3];

/// The stretches of `z` that a side has at one place, apart from each other.
pub(crate) type Heights = Vec<[f64; 2]>;

/// The triangles of the two sides that face their jaws.
pub(crate) fn seen(one: &[&Face], other: &[&Face], [x, y, z]: Axes) -> [Vec<Flat>; 2] {
    [flat(one, [x, y, z]), flat(other, [x, y.map(|c| -c), z])]
}

/// The triangles of a side that face its jaw, which lies towards `y`.
fn flat(faces: &[&Face], [x, y, z]: Axes) -> Vec<Flat> {
    let mut out = Vec::new();
    for f in faces {
        for t in &f.triangles {
            let [Some(a), Some(b), Some(c)] = t.map(|i| f.vertices.get(i)) else {
                continue;
            };
            if dot(cross(sub(*b, *a), sub(*c, *a)), y) > 0.0 {
                out.push([a, b, c].map(|p| [dot(*p, x), dot(*p, z)]));
            }
        }
    }
    out
}

/// Cuts the length at the corners of all `sides` and in small steps, and calls `see` for each piece,
/// from one end of the part to the other, with the ends of the piece and what each side has just
/// inside its two ends.
pub(crate) fn pieces<const N: usize>(
    sides: &[Vec<Flat>; N],
    mut see: impl FnMut([f64; 2], [[Heights; 2]; N]),
) {
    let mut corners: Vec<f64> = sides.iter().flatten().flatten().map(|p| p[0]).collect();
    corners.sort_by(f64::total_cmp);
    corners.dedup_by(|a, b| *a - *b < SAME);
    let (Some(from), Some(to)) = (corners.first(), corners.last()) else {
        return;
    };
    let step = STEP.max((to - from) / MOST);
    let mut sweeps = sides.each_ref().map(|side| Sweep::new(side));
    for w in corners.windows(2) {
        let pieces = ((w[1] - w[0]) / step).ceil().max(1.0);
        let size = (w[1] - w[0]) / pieces;
        for k in 0..pieces as usize {
            let ends = [w[0] + size * k as f64, w[0] + size * (k + 1) as f64];
            // Just inside the piece: at a corner itself the height can jump.
            let inside = [ends[0] + size * 1e-6, ends[1] - size * 1e-6];
            see(ends, sweeps.each_mut().map(|s| s.at(inside)));
        }
    }
}

/// The triangles of a side in the order of their first `x`. The places are looked at from one end
/// to the other, so only the few triangles that reach a place are cut there, not the whole side
/// (CamCraftLabs#1440).
struct Sweep {
    /// The first and the last `x` of each triangle.
    all: Vec<([f64; 2], Flat)>,
    /// The first of `all` that no place has reached yet.
    next: usize,
    /// Those of `all` that reach the place looked at, each with its last `x`.
    here: Vec<(f64, Flat)>,
}

impl Sweep {
    fn new(side: &[Flat]) -> Sweep {
        let ends = |t: &Flat| {
            let far = |[lo, hi]: [f64; 2], p: &[f64; 2]| [lo.min(p[0]), hi.max(p[0])];
            t.iter().fold([f64::MAX, f64::MIN], far)
        };
        let mut all: Vec<([f64; 2], Flat)> = side.iter().map(|t| (ends(t), *t)).collect();
        all.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        Sweep {
            all,
            next: 0,
            here: Vec::new(),
        }
    }

    /// What the side has at the places `a` and `b`. Neither lies before a place of an earlier call.
    fn at(&mut self, [a, b]: [f64; 2]) -> [Heights; 2] {
        let all = &self.all;
        self.here.retain(|(last, _)| *last >= a);
        while let Some((ends, t)) = all.get(self.next).filter(|t| t.0[0] <= b) {
            if ends[1] >= a {
                self.here.push((ends[1], *t));
            }
            self.next += 1;
        }
        [a, b].map(|x| {
            let cuts = self.here.iter().filter_map(|(_, t)| cut(t, x));
            heights(cuts.collect())
        })
    }
}

/// The stretches of `z` that these cuts have together, apart from each other.
fn heights(mut cuts: Heights) -> Heights {
    cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Heights = Vec::new();
    for c in cuts {
        match out.last_mut() {
            Some(l) if c[0] <= l[1] + SAME => l[1] = l[1].max(c[1]),
            _ => out.push(c),
        }
    }
    out
}

/// From where to where the triangle reaches along `z` at the place `x`.
fn cut(t: &Flat, x: f64) -> Option<[f64; 2]> {
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for k in 0..3 {
        let ([ax, az], [bx, bz]) = (t[k], t[(k + 1) % 3]);
        if (ax < x) != (bx < x) {
            let z = az + (bz - az) * (x - ax) / (bx - ax);
            (lo, hi) = (lo.min(z), hi.max(z));
        }
    }
    (lo <= hi).then_some([lo, hi])
}
