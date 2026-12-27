//! Where the fronts of the melt meet behind a hole (CamCraftLabs#1471). A hole goes through the
//! part along the pull, or ends on a thin floor. Two cells side by side are on a weld line when the ways to them go round
//! the hole on its two sides: then the ways together go once round it. The angle about the hole,
//! added up along each way, says so without a guess. When a way over the floor of a blind hole is
//! the quicker one, no fronts meet behind it. Provenance: our own geometry.

use crate::gate_place::WeldLine;
use crate::melt::{Front, NONE};
use crate::melt_grid::Cells;
use machinability::geom::{V, unit};
use std::collections::HashSet;
use std::f64::consts::PI;

type P = [f64; 2];
/// A blind hole is where the part is at most this share as deep along the pull as in the middle of
/// its columns (our own choice). A little more than a half, so that rounding does not cut a floor of
/// just a half into pieces.
const FLOOR: f64 = 0.501;

/// A way with this many cells in a row over the floor of a blind hole goes over the floor.
const CROSSED: usize = 2;

/// A hole: the middles of its columns along the pull, and their numbers in the box.
struct Hole {
    middles: Vec<P>,
    columns: HashSet<usize>,
    /// True when it ends on a floor.
    blind: bool,
}

/// The weld lines behind the holes along `pull`; none when the pull is not along an axis.
pub(crate) fn weld_lines(c: &Cells, f: &Front, pull: V) -> Vec<WeldLine> {
    let Some(k) = unit(pull).iter().position(|x| x.abs() > 1.0 - 1e-9) else {
        return Vec::new();
    };
    // Across the pull: X and Y for a pull along Z.
    let (u, v) = match k {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let flat = |i: usize| {
        let p = c.place[i];
        [p[u], p[v]]
    };
    holes(c, (u, v))
        .into_iter()
        .filter_map(|hole| {
            let over =
                |i: usize| hole.blind && hole.columns.contains(&(c.at[i][u] * c.n[v] + c.at[i][v]));
            behind(c, f, &flat, &hole.middles, &over)
        })
        .collect()
}

/// The holes: each a group of columns along the pull, closed in by the part, that hold nothing of
/// the part, or that hold a thin floor and no hole through it.
fn holes(c: &Cells, (u, v): (usize, usize)) -> Vec<Hole> {
    // The lines along Z, Y and X, in the order of the columns.
    let Some(depth) = c.depth.get(u + v - 1) else {
        return Vec::new();
    };
    let mut deep: Vec<f64> = depth.iter().copied().filter(|d| *d > 0.0).collect();
    deep.sort_by(f64::total_cmp);
    let floor = FLOOR * deep.get(deep.len() / 2).copied().unwrap_or(0.0);
    let mut out = groups(c, (u, v), |s| depth[s] == 0.0);
    let low = groups(c, (u, v), |s| depth[s] < floor);
    for mut hole in low {
        hole.blind = hole.columns.iter().all(|s| depth[*s] > 0.0);
        if hole.blind {
            out.push(hole);
        }
    }
    out
}

/// The groups of columns side by side for which `open` holds, without those at the edge of the box.
fn groups(c: &Cells, (u, v): (usize, usize), open: impl Fn(usize) -> bool) -> Vec<Hole> {
    let (nu, nv) = (c.n[u], c.n[v]);
    let mut seen: Vec<bool> = (0..nu * nv).map(|s| !open(s)).collect();
    let first = c.centre_of([0; 3]);
    let mut out = Vec::new();
    for start in 0..nu * nv {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let (mut todo, mut closed) = (vec![start], true);
        let mut hole = Hole {
            middles: Vec::new(),
            columns: HashSet::new(),
            blind: false,
        };
        while let Some(s) = todo.pop() {
            let (i, j) = (s / nv, s % nv);
            hole.columns.insert(s);
            let middle = [first[u] + i as f64 * c.h, first[v] + j as f64 * c.h];
            hole.middles.push(middle);
            if i == 0 || j == 0 || i + 1 == nu || j + 1 == nv {
                closed = false;
            }
            let next = [
                (i > 0).then(|| s - nv),
                (i + 1 < nu).then(|| s + nv),
                (j > 0).then(|| s - 1),
                (j + 1 < nv).then(|| s + 1),
            ];
            for x in next.into_iter().flatten() {
                if !std::mem::replace(&mut seen[x], true) {
                    todo.push(x);
                }
            }
        }
        if closed {
            out.push(hole);
        }
    }
    out
}

/// The line behind one hole, from where the fronts meet first to its far end.
/// `over` says which cells are in the floor of the hole.
fn behind(
    c: &Cells,
    f: &Front,
    flat: &dyn Fn(usize) -> P,
    hole: &[P],
    over: &dyn Fn(usize) -> bool,
) -> Option<WeldLine> {
    let n = hole.len() as f64;
    let mid = hole
        .iter()
        .fold([0.0; 2], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
    let gap = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]);
    // The point that the angle is taken about is in the hole, also when the hole is bent.
    let eye = *hole
        .iter()
        .min_by(|a, b| gap(**a, mid).total_cmp(&gap(**b, mid)))?;
    let angle = |i: usize| {
        let p = flat(i);
        (p[1] - eye[1]).atan2(p[0] - eye[0])
    };
    let turn = |from: f64, to: f64| {
        let d = to - from;
        d - 2.0 * PI * (d / (2.0 * PI)).round()
    };
    // The angle that the way to each cell has turned about the hole. The cells at the gate are close
    // together, so their angles are taken from the first one, not from the cut at 180 deg.
    let mut turned = vec![0.0; c.count()];
    // How many cells of the way are over the floor. A cell beside the wall of the hole can be in one
    // of its columns too, so a single one does not count.
    let mut floor = vec![0usize; c.count()];
    let first = f.order.first().map(|i| angle(*i))?;
    for &i in &f.order {
        let before = floor.get(f.parent[i]).copied().unwrap_or(0);
        floor[i] = if over(i) || before >= CROSSED {
            before + 1
        } else {
            0
        };
        turned[i] = if f.parent[i] == NONE {
            first + turn(first, angle(i))
        } else {
            let p = f.parent[i];
            turned[p] + turn(angle(p), angle(i))
        };
    }
    let mut meet: Vec<(f64, P)> = Vec::new();
    for &i in &f.order {
        for o in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
            let Some(j) = c.next(i, o) else {
                continue;
            };
            let round = floor[i].max(floor[j]) < CROSSED;
            if round && (turned[i] - turned[j]).abs() > PI {
                let (a, b) = (flat(i), flat(j));
                meet.push((
                    f.ratio[i].max(f.ratio[j]),
                    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
                ));
            }
        }
    }
    let from = meet.iter().min_by(|a, b| a.0.total_cmp(&b.0))?.1;
    let far = |p: &P| gap(*p, from);
    let to = meet
        .iter()
        .map(|m| m.1)
        .max_by(|a, b| far(a).total_cmp(&far(b)))?;
    Some(WeldLine {
        hole: mid,
        // As wide as a round hole of its area.
        hole_mm: 2.0 * (n * c.h * c.h / PI).sqrt(),
        from,
        to,
        inside: true,
    })
}
