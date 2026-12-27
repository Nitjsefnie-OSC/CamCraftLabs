//! Whether the part is a solid body between one tip on one soft jaw and two on the other
//! (CamCraftLabs#1440). There the jaws do not press opposite each other, so a sheet, a rim or a
//! spoke would bend. The part is cut level by level, square to the tool, over the height that is
//! held. In each cut the triangle between the three tips must be solid: then the force goes straight
//! from the one tip to the two others, and a solid triangle cannot fold.
//! Provenance: our own geometry on the triangles of the part; that a triangle keeps its shape is
//! school mechanics.

use crate::geom::{Mesh, V, dot};
use crate::outline::FACING;
use crate::soft_places::{Axes, SAME};
use std::collections::BTreeMap;

/// The space between the two tips (between two teeth) is at most this much of the way from jaw to
/// jaw deep: the same third of air that `pair` allows between plain jaws.
const SPACE: f64 = 1.0 / 3.0;
/// Ends of lines nearer than this (mm) belong together.
const JOIN: f64 = 0.01;
/// The held height is cut at the corners of the part, but no closer than in so many steps.
const LEVELS: f64 = 200.0;

/// A point of a cut: along the jaws, and how far it is from the jaw with the two tips.
type P = [f64; 2];
type Line = [P; 2];
/// A triangle of the part: each corner as a point of a cut, and its height.
type Seen = [(P, f64); 3];

/// The middles of the three tips along the jaws.
pub(crate) struct Three {
    pub tip: f64,
    pub two: [f64; 2],
    /// The width of the widest tip.
    pub wide: f64,
    /// The one tip is on the jaw towards `y`.
    pub first: bool,
}

/// Whether the part is solid between the three tips over the heights `band`. The jaw towards `y`
/// stands at `far`, and the jaws are `gap` apart.
pub(crate) fn solid(
    mesh: &Mesh,
    [x, y, z]: Axes,
    (far, gap): (f64, f64),
    band: [f64; 2],
    three: &Three,
) -> bool {
    // The force leans no more than the sides that a jaw may press on.
    let lean = (1.0 - FACING * FACING).sqrt() / FACING;
    if three.two.iter().any(|t| (t - three.tip).abs() > lean * gap) {
        return false;
    }
    let seen = |p: V| {
        let from = dot(p, y) - far;
        let from = if three.first { from + gap } else { -from };
        ([dot(p, x), from], dot(p, z))
    };
    let all = mesh.tris.iter().map(|t| [t.a, t.b, t.c].map(seen));
    let near = all.filter(|t| {
        t.iter().any(|p| p.1 > band[0] + SAME) && t.iter().any(|p| p.1 < band[1] - SAME)
    });
    let near: Vec<Seen> = near.collect();
    let levels = levels(&near, band);
    !levels.is_empty()
        && levels.iter().all(|z| {
            let lines: Vec<Line> = near.iter().filter_map(|t| cut(t, *z)).collect();
            cut_is_solid(&lines, three, gap)
        })
}

/// The levels to cut at: just inside both ends of each stretch without a corner.
fn levels(tris: &[Seen], [low, top]: [f64; 2]) -> Vec<f64> {
    let least = ((top - low) / LEVELS).max(SAME);
    let mut corners: Vec<f64> = tris.iter().flatten().map(|p| p.1).collect();
    corners.retain(|z| *z > low + least && *z < top - least);
    corners.extend([low, top]);
    corners.sort_by(f64::total_cmp);
    corners.dedup_by(|next, last| *next - *last < least && *next < top);
    let stretches = corners.windows(2).filter(|w| w[1] - w[0] > SAME);
    stretches
        .flat_map(|w| {
            let inside = (w[1] - w[0]) * 1e-4;
            [w[0] + inside, w[1] - inside]
        })
        .collect()
}

/// The line in which the level `z` cuts a triangle.
fn cut(t: &Seen, z: f64) -> Option<Line> {
    let mut ends = (0..3).filter_map(|k| {
        let (a, b) = (t[k], t[(k + 1) % 3]);
        // From the lower end, so that two triangles find the same point on their common edge.
        let (a, b) = if a.1 <= b.1 { (a, b) } else { (b, a) };
        (a.1 < z && z <= b.1).then(|| {
            let s = (z - a.1) / (b.1 - a.1);
            [0, 1].map(|i| a.0[i] + (b.0[i] - a.0[i]) * s)
        })
    });
    Some([ends.next()?, ends.next()?])
}

/// Whether the triangle between the three tips is solid in one cut.
fn cut_is_solid(lines: &[Line], three: &Three, gap: f64) -> bool {
    let tip = [three.tip, gap];
    let two = three.two.map(|x| [x, 0.0]);
    // The middle of a tip that leans or is round lies less than this behind its jaw.
    let slack = three.wide / 2.0;
    let of = joined(lines);
    // Both ways from the one tip start and end on the outline, and cross it nowhere else.
    let mut outline = None;
    for to in two {
        let long = (to[0] - tip[0]).hypot(to[1] - tip[1]);
        let hits = lines.iter().zip(&of).filter_map(|(l, id)| {
            let s = crossing(l, tip, to)? * long;
            (s > -slack && s < long + slack).then_some((s, *id))
        });
        let hits: Vec<(f64, usize)> = hits.collect();
        let start: Vec<_> = hits.iter().filter(|h| h.0 <= slack).collect();
        let end: Vec<_> = hits.iter().filter(|h| h.0 >= long - slack).collect();
        let ([start], [end]) = (&start[..], &end[..]) else {
            return false;
        };
        let own = *outline.get_or_insert(start.1);
        if start.1 != own || end.1 != own || hits.iter().filter(|h| h.1 == own).count() != 2 {
            return false;
        }
    }
    let Some(own) = outline else {
        return false;
    };
    let mut holes = Vec::new();
    for (l, id) in lines.iter().zip(&of) {
        let Some([low, high]) = inside(l, tip, two) else {
            continue;
        };
        if *id != own {
            holes.push(*id);
        } else if high > gap * SPACE && low < gap - slack {
            return false; // deeper than the space between two teeth
        }
    }
    holes.sort_unstable();
    holes.dedup();
    holes.iter().all(|h| walled(lines, &of, *h))
}

/// The material round the hole `h` is everywhere at least as thick as the hole is wide: a block with
/// a bore, and not a rim, a pair of spokes or a frame.
fn walled(lines: &[Line], of: &[usize], h: usize) -> bool {
    let (hole, rest): (Vec<_>, Vec<_>) = lines.iter().zip(of).partition(|(_, id)| **id == h);
    // The widest of eight directions; the 1.02 makes up for those between them.
    let widths = (0..8).map(|k| {
        let (sin, cos) = (f64::from(k) * std::f64::consts::PI / 8.0).sin_cos();
        let points = hole.iter().flat_map(|(l, _)| l.iter());
        let [lo, hi] = points
            .map(|p| p[0] * cos + p[1] * sin)
            .fold([f64::MAX, f64::MIN], |[lo, hi], t| [lo.min(t), hi.max(t)]);
        hi - lo
    });
    let wide = widths.fold(0.0, f64::max) * 1.02;
    // What lies this far outside the box round the hole is clear of it.
    let ends = |i: usize| {
        let at = hole.iter().flat_map(|(l, _)| l.iter()).map(|p| p[i]);
        at.fold([f64::MAX, f64::MIN], |[lo, hi], t| [lo.min(t), hi.max(t)])
    };
    let round = [ends(0), ends(1)];
    let mut near = rest.iter().map(|(l, _)| *l).filter(|l| {
        (0..2).all(|i| {
            l[0][i].min(l[1][i]) < round[i][1] + wide && l[0][i].max(l[1][i]) > round[i][0] - wide
        })
    });
    let clear = |a: &Line, b: &Line| a.iter().all(|p| distance(*p, b) >= wide);
    near.all(|m| hole.iter().all(|(l, _)| clear(l, m) && clear(m, l)))
}

/// How far the point `p` is from a line.
fn distance(p: P, [a, b]: &Line) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let long = dx * dx + dy * dy;
    let s = if long > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - s * dx).hypot(p[1] - a[1] - s * dy)
}

/// On which side of the way from `a` to `b` the point `p` lies: more than 0 on its left.
fn side(a: P, b: P, p: P) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// Where a line crosses the endless one through `from` and `to`: 0 at `from`, 1 at `to`.
fn crossing(line: &Line, from: P, to: P) -> Option<f64> {
    let [a, b] = line.map(|p| side(from, to, p));
    if (a < 0.0) == (b < 0.0) {
        return None;
    }
    let s = a / (a - b);
    let at = [0, 1].map(|i| line[0][i] + (line[1][i] - line[0][i]) * s);
    let way = [to[0] - from[0], to[1] - from[1]];
    let long = way[0] * way[0] + way[1] * way[1];
    Some(((at[0] - from[0]) * way[0] + (at[1] - from[1]) * way[1]) / long)
}

/// How far from the two tips `a` and `b`, at least and at most, a line lies inside the triangle of
/// the three.
fn inside(line: &Line, tip: P, [a, b]: [P; 2]) -> Option<[f64; 2]> {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (p, q) in [(a, b), (b, tip), (tip, a)] {
        let [s, t] = line.map(|c| side(p, q, c));
        match (s > 0.0, t > 0.0) {
            (false, false) => return None,
            (true, false) => to = to.min(s / (s - t)),
            (false, true) => from = from.max(s / (s - t)),
            (true, true) => {}
        }
    }
    let at = |s: f64| line[0][1] + (line[1][1] - line[0][1]) * s;
    (to > from).then(|| [at(from).min(at(to)), at(from).max(at(to))])
}

/// For each line the number of the outline that it belongs to: lines whose ends meet have the same.
/// An outline that does not close falls into pieces that touch, and `walled` refuses those.
fn joined(lines: &[Line]) -> Vec<usize> {
    let mut up: Vec<usize> = (0..lines.len()).collect();
    let mut cells: BTreeMap<[i64; 2], usize> = BTreeMap::new();
    for (i, line) in lines.iter().enumerate() {
        for p in line {
            let [cx, cy] = p.map(|c| (c / JOIN).floor() as i64);
            for (dx, dy) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy))) {
                if let Some(j) = cells.get(&[cx + dx, cy + dy]) {
                    let (a, b) = (root(&mut up, i), root(&mut up, *j));
                    up[a] = b;
                }
            }
            cells.entry([cx, cy]).or_insert(i);
        }
    }
    (0..lines.len()).map(|i| root(&mut up, i)).collect()
}

fn root(up: &mut [usize], mut i: usize) -> usize {
    while up[i] != i {
        up[i] = up[up[i]];
        i = up[i];
    }
    i
}

#[cfg(test)]
#[path = "soft_body_tests.rs"]
mod tests;
