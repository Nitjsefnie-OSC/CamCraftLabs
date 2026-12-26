//! What the two soft jaws touch (CamCraftLabs#1294), measured at places along the jaws: at each
//! place, the height that both sides of the part have there. The two sides are seen square to the
//! jaws, so a side that leans or is round counts as high as it stands (the shop mills the block to
//! it), and how a modeller splits a side into faces changes nothing.
//! Provenance: our own geometry on the triangles of the faces.

use crate::brep::Face;
use crate::geom::{V, cross, dot, sub};
use crate::jaws_geo::TOUCH;

/// The places along the jaws are at most this far apart (mm), or as far as [`MOST`] places need.
/// The corners of the faces always are places, so upright sides are measured exactly.
const STEP: f64 = 0.25;
const MOST: f64 = 2000.0;
/// Lengths within this (mm) are the same.
const SAME: f64 = 1e-6;

/// The frame of the jaws: `x` along them, `y` towards the first of the two sides, `z` along the
/// tool.
pub(crate) type Axes = [V; 3];

/// The jaws: how high up they reach at most (along `z`), how wide they are, and the least height
/// and length to touch.
pub(crate) struct Reach {
    pub ceiling: f64,
    pub wide: f64,
    pub min: f64,
}

/// Where both jaws touch the part best.
#[derive(Debug)]
pub(crate) struct Contact {
    /// At every place over `length`, both jaws touch at least this height.
    pub height: f64,
    pub length: f64,
    /// The middle of the length, along `x`.
    pub middle: f64,
    /// The highest point that both touch there, along `z`.
    pub top: f64,
}

/// A piece of the length: what both sides have there.
struct Cell {
    ends: [f64; 2],
    height: f64,
    top: f64,
}

/// The stretch along the jaws where both jaws touch the most: the largest height by length, each
/// at least the grip of the settings. The error is the most height that they touch over that
/// length, when it is less than the grip.
pub(crate) fn shared(
    one: &[&Face],
    other: &[&Face],
    [x, y, z]: Axes,
    jaws: &Reach,
) -> Result<Contact, f64> {
    let back = y.map(|c| -c);
    let sides = [flat(one, [x, y, z]), flat(other, [x, back, z])];
    let cells = cells(&sides, jaws.ceiling);
    let (mut best, mut most): (Option<Contact>, f64) = (None, 0.0);
    for (i, c) in cells.iter().enumerate() {
        let holds = |o: &&Cell| o.height >= c.height - SAME;
        let left = cells[..i].iter().rev().take_while(holds).count();
        let right = cells[i..].iter().take_while(holds).count();
        let run = &cells[i - left..i + right];
        let (Some(first), Some(last)) = (run.first(), run.last()) else {
            continue;
        };
        let long = last.ends[1] - first.ends[0];
        if long < jaws.min - TOUCH {
            continue;
        }
        most = most.max(c.height);
        let length = long.min(jaws.wide);
        let area = c.height * length;
        if c.height < jaws.min - TOUCH
            || best
                .as_ref()
                .is_some_and(|b| area <= b.height * b.length + SAME)
        {
            continue;
        }
        let middle = (first.ends[0] + last.ends[1]) / 2.0;
        // A run longer than the jaws: only what lies between their ends.
        let near = |o: &&Cell| {
            o.ends[1] > middle - length / 2.0 + SAME && o.ends[0] < middle + length / 2.0 - SAME
        };
        best = Some(Contact {
            height: c.height,
            length,
            middle,
            top: run
                .iter()
                .filter(near)
                .map(|o| o.top)
                .fold(f64::MIN, f64::max),
        });
    }
    best.ok_or(most)
}

type Flat = [[f64; 2]; 3];

/// The triangles of a side that face its jaw, seen along `y`: `x` and `z` of their corners.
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

/// The length cut at the corners of the faces and in small steps, with what both sides have in
/// each piece: the lesser of its two ends.
fn cells(sides: &[Vec<Flat>; 2], ceiling: f64) -> Vec<Cell> {
    let mut corners: Vec<f64> = sides.iter().flatten().flatten().map(|p| p[0]).collect();
    corners.sort_by(f64::total_cmp);
    corners.dedup_by(|a, b| *a - *b < SAME);
    let (Some(from), Some(to)) = (corners.first(), corners.last()) else {
        return Vec::new();
    };
    let step = STEP.max((to - from) / MOST);
    let mut out = Vec::new();
    for w in corners.windows(2) {
        let pieces = ((w[1] - w[0]) / step).ceil().max(1.0);
        let size = (w[1] - w[0]) / pieces;
        for k in 0..pieces as usize {
            let ends = [w[0] + size * k as f64, w[0] + size * (k + 1) as f64];
            // Just inside the piece: at a corner itself the height can jump.
            let (a, b) = (ends[0] + size * 1e-6, ends[1] - size * 1e-6);
            let (a, b) = (both(sides, a, ceiling), both(sides, b, ceiling));
            out.push(Cell {
                ends,
                height: a.0.min(b.0),
                top: a.1.max(b.1),
            });
        }
    }
    out
}

/// How much height both sides have at the place `x`, below `ceiling`, and the top of it.
fn both(sides: &[Vec<Flat>; 2], x: f64, ceiling: f64) -> (f64, f64) {
    let [one, other] = [&sides[0], &sides[1]].map(|side| heights(side, x));
    let (mut height, mut top) = (0.0, f64::MIN);
    for a in &one {
        for b in &other {
            let (lo, hi) = (a[0].max(b[0]), a[1].min(b[1]).min(ceiling));
            if hi - lo > SAME {
                height += hi - lo;
                top = top.max(hi);
            }
        }
    }
    (height, top)
}

/// The stretches of `z` that a side has at the place `x`, apart from each other.
fn heights(side: &[Flat], x: f64) -> Vec<[f64; 2]> {
    let mut cuts: Vec<[f64; 2]> = side.iter().filter_map(|t| cut(t, x)).collect();
    cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<[f64; 2]> = Vec::new();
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

#[cfg(test)]
#[path = "soft_contact_tests.rs"]
mod tests;
