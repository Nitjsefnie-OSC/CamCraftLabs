//! The largest ball that fits in the part round each cell, for the way of the melt (`melt`). At the
//! root of a rib a line between two opposed faces runs the whole height of the rib; the ball that
//! fits there says how thick the root is.
//! Provenance: our own geometry; no outside source.

use crate::melt_grid::Cells;
use crate::topo::closest_on_triangle;
use machinability::geom::{Mesh, V, add, dot, len, scale, sub};

/// How often a ball is made smaller until it fits.
const SETTLE: usize = 24;
/// A ball that sticks out of a larger one by less than this share of a cell is not drawn (our own
/// choice, for the time in a thick part).
const SAME: f64 = 0.3;
/// A cell in the corner of a wall lies in no ball as large as the wall: it takes the largest one at
/// most this many cells away.
const ROUND: i64 = 2;
const NONE: usize = usize::MAX;

/// The middle and the radius.
type Ball = (V, f64);

/// The diameter of the largest ball near each cell, mm.
pub fn diameters(mesh: &Mesh, cells: &Cells) -> Vec<f64> {
    let mut seed = None;
    let balls: Vec<Ball> = (0..cells.count())
        .map(|i| ball(mesh, cells.centre(i), &mut seed))
        .collect();
    // From the largest ball down, so that the first ball over a cell is its largest.
    let mut order: Vec<usize> = (0..balls.len()).collect();
    order.sort_by(|a, b| balls[*b].1.total_cmp(&balls[*a].1).then(a.cmp(b)));
    let mut over = vec![NONE; balls.len()];
    for k in order {
        let (m, r) = balls[k];
        let larger = cells.moved(cells.cell(m), [0; 3]).map(|i| over[i]);
        let inside = larger.filter(|j| *j != NONE).is_some_and(|j| {
            let (n, s) = balls[j];
            len(sub(m, n)) + r <= s + SAME * cells.h
        });
        if !inside {
            cover(cells, &mut over, k, (m, r));
        }
        if over[k] == NONE {
            over[k] = k;
        }
    }
    let wide = |i: usize| balls.get(over[i]).map_or(0.0, |b| 2.0 * b.1);
    (0..cells.count())
        .map(|i| {
            let mut most = wide(i);
            for x in -ROUND..=ROUND {
                for y in -ROUND..=ROUND {
                    for z in -ROUND..=ROUND {
                        if let Some(j) = cells.moved(cells.at[i], [x, y, z]) {
                            most = most.max(wide(j));
                        }
                    }
                }
            }
            most
        })
        .collect()
}

/// Gives the ball `k` to the cells in it that no larger ball has.
fn cover(cells: &Cells, over: &mut [usize], k: usize, (m, r): Ball) {
    let lo = cells.cell(m.map(|x| x - r));
    let hi = cells.cell(m.map(|x| x + r));
    for x in lo[0]..=hi[0] {
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                if let Some(i) = cells.moved([x, y, z], [0; 3])
                    && over[i] == NONE
                    && len(sub(cells.centre(i), m)) <= r
                {
                    over[i] = k;
                }
            }
        }
    }
}

/// The largest ball that touches the surface where it is nearest to `p`, a point inside the part,
/// and holds `p`. `seed` is the triangle that was nearest last, often the nearest again.
fn ball(mesh: &Mesh, p: V, seed: &mut Option<usize>) -> Ball {
    let Some((q, gap)) = nearest(mesh, p, f64::INFINITY, seed).filter(|n| n.1 > 0.0) else {
        return (p, 0.0);
    };
    let u = scale(sub(p, q), 1.0 / gap);
    let Some((far, _)) = mesh.hit(p, u) else {
        return (p, gap);
    };
    // It is made smaller, still touching at `q`, until no other face reaches into it.
    let mut r = (gap + far) / 2.0;
    let mut last = *seed;
    for _ in 0..SETTLE {
        let m = add(q, scale(u, r));
        let Some((s, _)) = nearest(mesh, m, r * (1.0 - 1e-6), &mut last) else {
            return (m, r);
        };
        let v = sub(s, q);
        let along = 2.0 * dot(v, u);
        if along <= 0.0 {
            break;
        }
        r = (dot(v, v) / along).min(r);
        if r <= gap {
            break;
        }
    }
    (p, gap)
}

/// The point of the surface nearest to `p` and its distance, when that is under `below`.
fn nearest(mesh: &Mesh, p: V, below: f64, seed: &mut Option<usize>) -> Option<(V, f64)> {
    let (i, gap) = mesh.nearest(p, below, *seed, |t, most| {
        // A triangle whose plane is farther than the nearest so far is not nearer.
        if dot(sub(p, t.a), t.n).abs() > most + 1e-9 {
            f64::INFINITY
        } else {
            len(sub(p, closest_on_triangle(p, t.a, t.b, t.c)))
        }
    })?;
    *seed = Some(i);
    let t = mesh.tris.get(i)?;
    Some((closest_on_triangle(p, t.a, t.b, t.c), gap))
}
