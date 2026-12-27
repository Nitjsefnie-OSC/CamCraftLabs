//! Where the fronts of the melt meet behind a hole (CamCraftLabs#1471). A hole goes through the
//! part along the pull. Two cells side by side are on a weld line when the ways to them go round
//! the hole on its two sides: then the ways together go once round it. The angle about the hole,
//! added up along each way, says so without a guess. Provenance: our own geometry.

use crate::gate_place::WeldLine;
use crate::melt::{Front, NONE};
use crate::melt_grid::Cells;
use machinability::geom::{V, unit};
use std::f64::consts::PI;

type P = [f64; 2];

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
        let p = c.centre(i);
        [p[u], p[v]]
    };
    holes(c, (u, v))
        .into_iter()
        .filter_map(|hole| behind(c, f, &flat, &hole))
        .collect()
}

/// The holes: each a group of columns along the pull with no inside cell, closed in by the part.
/// Each column is given by its middle.
fn holes(c: &Cells, (u, v): (usize, usize)) -> Vec<Vec<P>> {
    let (nu, nv) = (c.n[u], c.n[v]);
    let mut seen = vec![false; nu * nv];
    for a in &c.at {
        seen[a[u] * nv + a[v]] = true;
    }
    let middle = c.at.first().map_or([0.0; 2], |a| {
        let p = c.centre(0);
        [p[u] - a[u] as f64 * c.h, p[v] - a[v] as f64 * c.h]
    });
    let mut out = Vec::new();
    for start in 0..nu * nv {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let (mut todo, mut hole, mut closed) = (vec![start], Vec::new(), true);
        while let Some(s) = todo.pop() {
            let (i, j) = (s / nv, s % nv);
            hole.push([middle[0] + i as f64 * c.h, middle[1] + j as f64 * c.h]);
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
fn behind(c: &Cells, f: &Front, flat: &dyn Fn(usize) -> P, hole: &[P]) -> Option<WeldLine> {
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
    let first = f.order.first().map(|i| angle(*i))?;
    for &i in &f.order {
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
            if (turned[i] - turned[j]).abs() > PI {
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
