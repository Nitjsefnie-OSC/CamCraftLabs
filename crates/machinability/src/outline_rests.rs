//! The directions in which a flat jaw comes to rest on the outline of a part (CamCraftLabs#1294):
//! square to each straight edge of its convex outline, as seen along the tool.
//! Provenance: the convex hull by the monotone chain (A. M. Andrew, 1979), from the published
//! literature; that the narrowest opening is flush with an edge of the hull is school geometry.

use crate::brep::Brep;
use crate::geom::{V, add, dot, scale};
use crate::sizes::square_to;

/// An edge of the outline shorter than this (mm) gives no direction.
const SHORT: f64 = 1e-3;
/// Two directions closer than this (the sine) are one.
const SAME: f64 = 1e-6;

type P = [f64; 2];

/// How far `c` lies to the left of the line from `a` to `b`, times its length.
fn left(a: P, b: P, c: P) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The corners of the convex hull, counterclockwise.
fn hull(mut points: Vec<P>) -> Vec<P> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    points.dedup();
    let half = |points: &mut dyn Iterator<Item = &P>| {
        let mut out: Vec<P> = Vec::new();
        for p in points {
            while let [.., a, b] = out[..]
                && left(a, b, *p) <= 1e-9
            {
                out.pop();
            }
            out.push(*p);
        }
        out.pop();
        out
    };
    let mut out = half(&mut points.iter());
    out.extend(half(&mut points.iter().rev()));
    out
}

/// How far two flat jaws open that close square to the tool direction `d` and flush with an edge of
/// the outline, and the direction out of the part at that edge: the smallest opening first, the
/// longer edge first of two with the same.
pub(crate) fn rests(brep: &Brep, d: V) -> Vec<(f64, V)> {
    let (u, v) = square_to(d);
    let points = brep.faces.iter().flat_map(|f| f.vertices.iter());
    let hull = hull(points.map(|p| [dot(*p, u), dot(*p, v)]).collect());
    let mut found: Vec<(f64, f64, P)> = Vec::new();
    for (i, a) in hull.iter().enumerate() {
        let b = hull[(i + 1) % hull.len()];
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let long = x.hypot(y);
        if long < SHORT {
            continue;
        }
        let n = [y / long, -x / long];
        let at = |p: &P| p[0] * n[0] + p[1] * n[1];
        let low = hull.iter().map(at).fold(f64::MAX, f64::min);
        found.push((at(a) - low, long, n));
    }
    // Openings that differ by rounding are the same.
    let rounded = |x: f64| (x * 1e6).round();
    found.sort_by(|a, b| {
        let open = rounded(a.0).total_cmp(&rounded(b.0));
        open.then(b.1.total_cmp(&a.1))
    });
    let mut out: Vec<(f64, P)> = Vec::new();
    for (open, _, n) in found {
        // The jaws close from both sides, so the opposite direction is the same one.
        let same = |(_, m): &(f64, P)| (m[0] * n[1] - m[1] * n[0]).abs() < SAME;
        if !out.iter().any(same) {
            out.push((open, n));
        }
    }
    let there = |n: P| add(scale(u, n[0]), scale(v, n[1]));
    out.into_iter().map(|(open, n)| (open, there(n))).collect()
}

#[cfg(test)]
mod tests {
    use super::{hull, left};

    #[test]
    fn the_hull_leaves_out_what_lies_inside_or_on_an_edge() {
        let points = vec![
            [0.0, 0.0],
            [2.0, 0.0],
            [4.0, 0.0],
            [4.0, 3.0],
            [2.0, 1.0],
            [0.0, 3.0],
            [0.0, 0.0],
        ];
        let h = hull(points);
        assert_eq!(h, [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]]);
        assert!(left(h[0], h[1], h[2]) > 0.0, "counterclockwise");
    }

    #[test]
    fn no_hull_of_one_point_or_none() {
        assert!(hull(Vec::new()).is_empty());
        assert!(hull(vec![[1.0, 1.0]]).is_empty());
    }
}
