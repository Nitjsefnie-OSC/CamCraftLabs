//! Which neighbour cells of a thin wall are joined inside the part (`melt_grid`). The lines through
//! the centres say it for two centres; for any other place a ray does. Where a thin wall folds, two
//! neighbours do not see each other, and the way between them bends in the fold.
//! Provenance: our own geometry; no outside source.

use crate::melt_grid::{Cells, WAYS};
use machinability::geom::{Mesh, V, add, dot, len, scale, sub};

/// Only walls thinner than this many cells are looked at again: in a thicker one the centres are
/// enough (our own choice).
const THIN: f64 = 2.0;
/// The bend is at most this many cells from the middle between the two places (our own choice).
const NEAR: f64 = 2.0;

/// True when the straight way from `a` to `b` stays inside the part.
pub(crate) fn sees(mesh: &Mesh, a: V, b: V) -> bool {
    let d = sub(b, a);
    let l = len(d);
    let near = 1e-6 + 1e-6 * l;
    l <= near
        || mesh
            .hit(a, scale(d, 1.0 / l))
            .is_none_or(|(t, _)| t >= l - near)
}

/// Joins the neighbours that the lines through the centres did not join.
pub(crate) fn join(c: &mut Cells, mesh: &Mesh) {
    for i in 0..c.count() {
        for (w, way) in WAYS.iter().enumerate() {
            if c.joined[i] & (1 << w) != 0 {
                continue;
            }
            let Some(j) = c.moved(c.at[i], *way) else {
                continue;
            };
            let centres = i < c.centres && j < c.centres;
            let (a, b) = (c.place[i], c.place[j]);
            if !centres && sees(mesh, a, b) {
                c.joined[i] |= 1 << w;
                continue;
            }
            if c.wall[i].min(c.wall[j]) >= THIN * c.h {
                continue;
            }
            let bend = fold((a, c.side[i]), (b, c.side[j]))
                .filter(|q| len(sub(*q, scale(add(a, b), 0.5))) <= NEAR * c.h)
                .filter(|q| sees(mesh, a, *q) && sees(mesh, *q, b));
            if let Some(q) = bend {
                c.joined[i] |= 1 << w;
                c.bends.insert((i.min(j), i.max(j)), q);
            }
        }
    }
}

/// The point nearest to the middle between `a` and `b` that is as deep in the wall of `a` as `a`,
/// and as deep in the wall of `b` as `b`; none when the walls are about parallel. `m` and `n` are
/// the normals of the walls.
fn fold((a, m): (V, V), (b, n): (V, V)) -> Option<V> {
    let mid = scale(add(a, b), 0.5);
    let c = dot(m, n);
    let det = 1.0 - c * c;
    if det < 0.01 || dot(m, m) < 0.5 || dot(n, n) < 0.5 {
        return None;
    }
    let (da, db) = (dot(m, sub(a, mid)), dot(n, sub(b, mid)));
    let (x, y) = ((da - c * db) / det, (db - c * da) / det);
    Some(add(mid, add(scale(m, x), scale(n, y))))
}
