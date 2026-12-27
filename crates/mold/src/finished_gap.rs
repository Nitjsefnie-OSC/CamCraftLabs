//! The least distance between two sets of triangles (CamCraftLabs#961), with the two points and
//! the two faces where it is.
//! Provenance: our own geometry. Two triangles that do not cross are nearest at a corner of one of
//! them or on a side of each; the nearest points of two segments are the textbook construction.

use crate::make_checks::inside;
use crate::topo::closest_on_triangle;
use machinability::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub};
use serde::Serialize;

/// Where two bodies, or two sides of one body, are nearest to each other.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Gap {
    pub mm: f64,
    /// The point and the face on the first set, and on the second.
    pub from: V,
    pub from_face: usize,
    pub to: V,
    pub to_face: usize,
}

fn corners(t: &Tri) -> [V; 3] {
    [t.a, t.b, t.c]
}

/// The nearest points of the segments `a`-`b` and `c`-`d`.
fn segments(a: V, b: V, c: V, d: V) -> (V, V) {
    let (u, v, w) = (sub(b, a), sub(d, c), sub(a, c));
    let (uu, uv, vv) = (dot(u, u), dot(u, v), dot(v, v));
    let (uw, vw) = (dot(u, w), dot(v, w));
    let part = |x: f64, whole: f64| {
        if whole > 0.0 {
            (x / whole).clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    let across = uu * vv - uv * uv;
    // Parallel segments: any place of the first one does, the second follows it.
    let s = if across > 1e-12 * uu * vv {
        part(uv * vw - vv * uw, across)
    } else {
        0.0
    };
    let t = part(uv * s + vw, vv);
    let s = part(uv * t - uw, uu);
    (add(a, scale(u, s)), add(c, scale(v, t)))
}

/// Where the segment `a`-`b` goes through the triangle.
fn through(a: V, b: V, t: &Tri) -> Option<V> {
    let (da, db) = (dot(sub(a, t.a), t.n), dot(sub(b, t.a), t.n));
    if da * db > 0.0 || da == db {
        return None;
    }
    let p = add(a, scale(sub(b, a), da / (da - db)));
    let v = corners(t);
    (0..3)
        .all(|k| dot(cross(sub(v[(k + 1) % 3], v[k]), sub(p, v[k])), t.n) >= 0.0)
        .then_some(p)
}

/// The nearest points of two triangles: one point twice where they cross.
fn triangles(s: &Tri, t: &Tri) -> (V, V) {
    let (p, q) = (corners(s), corners(t));
    let sides = [(0, 1), (1, 2), (2, 0)];
    for (i, j) in sides {
        let at = through(p[i], p[j], t).or_else(|| through(q[i], q[j], s));
        if let Some(at) = at {
            return (at, at);
        }
    }
    let on_t = p.map(|p| (p, closest_on_triangle(p, t.a, t.b, t.c)));
    let on_s = q.map(|q| (closest_on_triangle(q, s.a, s.b, s.c), q));
    let along = sides
        .iter()
        .flat_map(|(i, j)| sides.map(|(k, l)| segments(p[*i], p[*j], q[k], q[l])));
    let all = on_t.into_iter().chain(on_s).chain(along);
    all.min_by(|x, y| len(sub(x.1, x.0)).total_cmp(&len(sub(y.1, y.0))))
        .unwrap_or((s.a, t.a))
}

/// The least distance from `from` to `to`, of the pairs of triangles whose nearest points `keep`
/// takes (it gets both triangles and the way from the first point to the second).
pub fn gap(from: &Mesh, to: &Mesh, keep: impl Fn(&Tri, &Tri, V) -> bool) -> Option<Gap> {
    let mut best: Option<Gap> = None;
    for s in &from.tris {
        let mid = scale(add(s.a, add(s.b, s.c)), 1.0 / 3.0);
        // No point of `s` is farther from its middle than this. So a triangle at the distance d
        // from `s` is no farther from the middle than d + reach, and the tree may leave it out
        // when its box is.
        let round = corners(s).map(|p| len(sub(p, mid)));
        let reach = round.into_iter().fold(0.0, f64::max);
        let below = best.map_or(f64::INFINITY, |b| b.mm + reach);
        let near = to.nearest(mid, below, None, |t, most| {
            // The middle alone says that this one is too far, without the 15 pairs of parts.
            if len(sub(closest_on_triangle(mid, t.a, t.b, t.c), mid)) > most {
                return f64::INFINITY;
            }
            let (p, q) = triangles(s, t);
            if keep(s, t, sub(q, p)) {
                len(sub(q, p)) + reach
            } else {
                f64::INFINITY
            }
        });
        let Some(t) = near.and_then(|(i, _)| to.tris.get(i)) else {
            continue;
        };
        let (p, q) = triangles(s, t);
        best = Some(Gap {
            mm: len(sub(q, p)),
            from: p,
            from_face: s.face,
            to: q,
            to_face: t.face,
        });
    }
    best
}

/// The line of [`filled`] is moved this far off the edges of its face, mm.
const ASIDE_MM: f64 = 1e-4;
/// Less silicone than this on the line is the rounding of the files, mm.
const THIN_MM: f64 = 1e-3;

/// How far along `a`-`b` (0 to 1) the line goes through the triangle, its edges included.
fn cut(a: V, b: V, t: &[V; 3]) -> Option<f64> {
    let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
    let (da, db) = (dot(sub(a, t[0]), n), dot(sub(b, t[0]), n));
    if da * db > 0.0 || da == db {
        return None;
    }
    let k = da / (da - db);
    let p = add(a, scale(sub(b, a), k));
    // A cut too many does no harm, one too few hides a wall: so a little outside counts too.
    let holds = |i: usize| {
        let side = sub(t[(i + 1) % 3], t[i]);
        dot(cross(side, sub(p, t[i])), n) >= -1e-6 * len(side) * len(n)
    };
    (0..3).all(holds).then_some(k)
}

/// True when some of the way of `g`, from the mesh `from`, lies in the closed `body`. Each piece of
/// the way between two walls of the body is asked, so a thin skin counts wherever it lies.
pub fn filled(g: &Gap, from: &Mesh, body: &[[V; 3]]) -> bool {
    // The nearest point is often on an edge, and the way then runs in a wall of a pocket of the
    // same width. A little toward the middle of its own triangle it is in front of the face.
    let far = |t: &Tri| len(sub(closest_on_triangle(g.from, t.a, t.b, t.c), g.from));
    let own = from.tris.iter().filter(|t| t.face == g.from_face);
    let aside = own.min_by(|s, t| far(s).total_cmp(&far(t))).map(|t| {
        let way = sub(scale(add(t.a, add(t.b, t.c)), 1.0 / 3.0), g.from);
        scale(way, ASIDE_MM / len(way).max(ASIDE_MM))
    });
    let aside = aside.unwrap_or_default();
    let (a, b) = (add(g.from, aside), add(g.to, aside));
    let mut cuts: Vec<f64> = body.iter().filter_map(|t| cut(a, b, t)).collect();
    cuts.extend([0.0, 1.0]);
    cuts.sort_by(f64::total_cmp);
    cuts.windows(2).any(|w| {
        let middle = add(a, scale(sub(b, a), (w[0] + w[1]) / 2.0));
        (w[1] - w[0]) * g.mm > THIN_MM && inside(body, middle)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use machinability::geom::unit;

    fn tri(a: V, b: V, c: V) -> Tri {
        let x = cross(sub(b, a), sub(c, a));
        Tri {
            a,
            b,
            c,
            n: unit(x),
            face: 0,
            area: len(x) / 2.0,
        }
    }

    fn apart(s: &Tri, t: &Tri) -> f64 {
        let (p, q) = triangles(s, t);
        len(sub(q, p))
    }

    #[test]
    fn the_nearest_points_of_two_triangles() {
        let flat = tri([0.0; 3], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]);
        // A corner over the middle.
        let corner = tri([2.0, 2.0, 3.0], [2.0, 2.0, 9.0], [4.0, 2.0, 9.0]);
        assert!((apart(&flat, &corner) - 3.0).abs() < 1e-12);
        assert!((apart(&corner, &flat) - 3.0).abs() < 1e-12);
        // Two sides that cross in space: x = 0..10 at y = 0, and y = -5..5 at x = 5, 2 lower.
        let side = tri([5.0, -5.0, -2.0], [5.0, 5.0, -2.0], [5.0, 0.0, -9.0]);
        assert!((apart(&flat, &side) - 2.0).abs() < 1e-12);
        // One through the other.
        let spike = tri([2.0, 2.0, -1.0], [2.0, 2.0, 1.0], [3.0, 2.0, 1.0]);
        assert_eq!(apart(&flat, &spike), 0.0);
        // Side by side in one plane: parallel sides 4 apart.
        let beside = tri([0.0, -4.0, 0.0], [10.0, -4.0, 0.0], [0.0, -9.0, 0.0]);
        assert!((apart(&flat, &beside) - 4.0).abs() < 1e-12);
    }

    #[test]
    fn the_tree_gives_the_answer_of_every_pair() {
        // Triangles of many sizes from a plain generator, in two clouds.
        let mut seed = 7u64;
        let mut next = || {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as f64 / (1u64 << 31) as f64
        };
        for round in 0..20 {
            let mut cloud = |shift: f64| {
                let mut tris = Vec::new();
                for k in 0..60 {
                    let size = if k % 9 == 0 { 20.0 } else { 2.0 };
                    let o = [30.0 * next() + shift, 30.0 * next(), 30.0 * next()];
                    let mut p = || add(o, [size * next(), size * next(), size * next()]);
                    tris.push(tri(p(), p(), p()));
                }
                Mesh {
                    tris,
                    lo: [0.0; 3],
                    hi: [0.0; 3],
                    index: Default::default(),
                }
            };
            let (a, b) = (cloud(0.0), cloud(25.0 + 2.0 * f64::from(round)));
            let every = a
                .tris
                .iter()
                .flat_map(|s| b.tris.iter().map(|t| apart(s, t)));
            let want = every.fold(f64::MAX, f64::min);
            let got = gap(&a, &b, |_, _, _| true).expect("a gap");
            assert!((got.mm - want).abs() < 1e-9, "{round}: {got:?}, not {want}");
            assert!((len(sub(got.to, got.from)) - got.mm).abs() < 1e-12);
        }
    }
}
