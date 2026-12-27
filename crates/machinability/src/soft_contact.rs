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
    /// At every place that counts in `length`, both jaws touch at least this height.
    pub height: f64,
    /// All these places together, without the gaps between them (a slot, the space between teeth).
    pub length: f64,
    /// The middle of the jaws, along `x`.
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

/// The places along the jaws where both jaws touch the most: the largest height by length, of the
/// places between the ends of the jaws. They reach over at least the grip of the settings, so the
/// part does not turn, and the height is at least the grip too. Where the places are shorter
/// together than the grip (the tips of teeth), the height counts by that share. The error is the
/// most height that counts so, when it is less than the grip.
pub(crate) fn shared(
    one: &[&Face],
    other: &[&Face],
    [x, y, z]: Axes,
    jaws: &Reach,
) -> Result<Contact, f64> {
    let back = y.map(|c| -c);
    let sides = [flat(one, [x, y, z]), flat(other, [x, back, z])];
    let cells = cells(&sides, jaws.ceiling);
    let mut levels: Vec<f64> = cells.iter().map(|c| c.height).collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup_by(|a, b| *a - *b < SAME);
    let (mut best, mut most): (Option<Contact>, f64) = (None, 0.0);
    for height in levels.into_iter().rev().filter(|h| *h > SAME) {
        let held: Vec<&Cell> = cells.iter().filter(|c| c.height >= height - SAME).collect();
        let runs = runs(&held);
        let less = |length: f64| {
            let area = best.as_ref().map(|b| b.height * b.length);
            area.is_some_and(|a| height * length <= a + SAME)
        };
        // All of them together would not be more than what is found already.
        if less(within(&runs, [f64::MIN, f64::MAX]).min(jaws.wide)) {
            continue;
        }
        let Some([from, to]) = window(&runs, jaws) else {
            continue;
        };
        let length = within(&runs, [from, to]);
        let counts = height * (length / (jaws.min - TOUCH)).min(1.0);
        most = most.max(counts);
        if counts < jaws.min - TOUCH || less(length) {
            continue;
        }
        let near = |c: &&&Cell| c.ends[1] > from + SAME && c.ends[0] < to - SAME;
        best = Some(Contact {
            height,
            length,
            middle: (from + to) / 2.0,
            top: (held.iter().filter(near))
                .map(|c| c.top)
                .fold(f64::MIN, f64::max),
        });
    }
    best.ok_or(most)
}

/// The places as stretches with a gap between each two.
fn runs(held: &[&Cell]) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = Vec::new();
    for c in held {
        match out.last_mut() {
            Some(l) if c.ends[0] - l[1] < SAME => l[1] = c.ends[1],
            _ => out.push(c.ends),
        }
    }
    out
}

/// Where the ends of the jaws stand for the stretches `runs`: in the middle of all of them, so that a
/// slot or a notch does not push the jaws to one end of the part. Only when less than half as much
/// lies there as at the best place do they stand at that one (the nearest to the middle, when
/// several are as good). None when the places between them reach over less than the grip.
fn window(runs: &[[f64; 2]], jaws: &Reach) -> Option<[f64; 2]> {
    let (first, last) = (runs.first()?[0], runs.last()?[1]);
    let middle = (first + last) / 2.0;
    let holds = |w: [f64; 2]| {
        let mut inside = runs.iter().filter(|r| r[1] > w[0] && r[0] < w[1]);
        let Some(a) = inside.next() else { return false };
        let b = inside.next_back().unwrap_or(a);
        b[1].min(w[1]) - a[0].max(w[0]) >= jaws.min - TOUCH
    };
    let centred = [middle - jaws.wide / 2.0, middle + jaws.wide / 2.0];
    if last - first <= jaws.wide {
        return Some(centred).filter(|w| holds(*w));
    }
    // At the best place, one end of the jaws is at an end of a stretch.
    let starts = runs.iter().flatten().flat_map(|e| [*e, e - jaws.wide]);
    let mut best: Option<([f64; 2], f64)> = None;
    for start in starts.map(|s| s.clamp(first, last - jaws.wide)) {
        let w = [start, start + jaws.wide];
        let long = within(runs, w);
        let off = |w: [f64; 2]| (w[0] - centred[0]).abs();
        let better = best
            .is_none_or(|(b, most)| long > most + SAME || long > most - SAME && off(w) < off(b));
        if better && holds(w) {
            best = Some((w, long));
        }
    }
    let most = best.map_or(0.0, |(_, long)| long);
    if holds(centred) && within(runs, centred) >= most / 2.0 {
        return Some(centred);
    }
    best.map(|(w, _)| w)
}

/// How much of the stretches lies between two places, without the gaps.
fn within(runs: &[[f64; 2]], [from, to]: [f64; 2]) -> f64 {
    let part = |r: &[f64; 2]| (r[1].min(to) - r[0].max(from)).max(0.0);
    runs.iter().map(part).sum()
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
/// each piece.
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
            let at = [a, b].map(|x| [&sides[0], &sides[1]].map(|side| heights(side, x)));
            let (height, top) = both(&at, ceiling);
            out.push(Cell { ends, height, top });
        }
    }
    out
}

/// How much height both sides have all along a piece, below `ceiling`, and the top of it, from
/// their stretches at its two ends. No corner lies between the ends, so what two stretches share is
/// nowhere less than at one of them; the pairs are taken one by one, because one pair can end where
/// another begins. When a stretch splits in the piece, the lesser sum of the two ends counts.
fn both(at: &[[Vec<[f64; 2]>; 2]; 2], ceiling: f64) -> (f64, f64) {
    let mut top = f64::MIN;
    let [a, b] = at.each_ref().map(|[one, other]| {
        let mut shares = Vec::new();
        for (p, q) in one.iter().flat_map(|p| other.iter().map(move |q| (p, q))) {
            let hi = p[1].min(q[1]).min(ceiling);
            let share = (hi - p[0].max(q[0])).max(0.0);
            if share > SAME {
                top = top.max(hi);
            }
            shares.push(share);
        }
        shares
    });
    let same = (0..2).all(|side| at[0][side].len() == at[1][side].len());
    let height = if same {
        a.iter().zip(&b).map(|(p, q)| p.min(*q)).sum()
    } else {
        a.iter().sum::<f64>().min(b.iter().sum())
    };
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
