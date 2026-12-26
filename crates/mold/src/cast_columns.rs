//! The air of a part in columns along the pull (CamCraftLabs#1406): a grid of rays, and on each
//! one the stretches of air between metal and metal. A stretch has its exact length, so a thin
//! hollow in a large part is measured as well as one in a small part.
//! Provenance: our own geometry.

use machinability::geom::{Mesh, V, add, cross, dot, scale, unit};
use std::f64::consts::PI;

/// The smallest distance between two columns, in mm.
const STEP_MM: f64 = 0.5;
/// At most about this many columns; a large part gets a wider step.
const MAX_COLUMNS: f64 = 20_000.0;
/// Lines across the pull that are looked along from a point: one each 10 degrees, so that the
/// answer does not depend on how the part is turned about the pull.
const LINES: usize = 18;
/// The most heights at which a column is looked at.
const HEIGHTS: f64 = 64.0;
/// Stretches shorter than this, in mm, are none.
pub const EPS: f64 = 1e-4;

/// An end of a stretch: its height, and the face of the part there, if there is one.
type End = (f64, Option<usize>);

/// A stretch of air on a column, from `lo` to `hi` along the pull.
#[derive(Debug, Clone)]
pub struct Air {
    pub column: usize,
    pub lo: f64,
    pub hi: f64,
    /// The face of the part at each end; None where the air goes on out of the part.
    pub ends: [Option<usize>; 2],
}

impl Air {
    /// True when there is metal above and below, so that neither half of the mold reaches it.
    pub fn is_trapped(&self) -> bool {
        self.ends.iter().all(Option::is_some)
    }
}

pub struct Columns<'a> {
    pub mesh: &'a Mesh,
    /// Two directions across the pull, and the pull.
    pub axes: [V; 3],
    lo: [f64; 2],
    /// The distance between two columns.
    pub h: f64,
    n: [usize; 2],
    pub air: Vec<Air>,
    /// The first stretch of each column in `air`, and the end of the last column.
    first: Vec<usize>,
}

impl<'a> Columns<'a> {
    pub fn build(mesh: &'a Mesh, pull: V) -> Columns<'a> {
        let k = (0..3)
            .min_by(|a, b| pull[*a].abs().total_cmp(&pull[*b].abs()))
            .unwrap_or(0);
        let mut e = [0.0; 3];
        e[k] = 1.0;
        let u = unit(cross(pull, e));
        let axes = [u, cross(pull, u), pull];
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in mesh.tris.iter().flat_map(|t| [t.a, t.b, t.c]) {
            for k in 0..3 {
                lo[k] = lo[k].min(dot(p, axes[k]));
                hi[k] = hi[k].max(dot(p, axes[k]));
            }
        }
        let size = [0, 1].map(|k| (hi[k] - lo[k]).max(EPS));
        let area: f64 = size.iter().product();
        let h = STEP_MM.max((area / MAX_COLUMNS).sqrt());
        // A column of air on each side, with the part in the middle of the grid.
        let mut n = size.map(|d| (d / h).ceil() as usize + 2);
        if mesh.tris.is_empty() {
            n = [0, 0];
        }
        let start = [0, 1].map(|k| (lo[k] + hi[k] - n[k] as f64 * h) / 2.0);
        let mut c = Columns {
            mesh,
            axes,
            lo: start,
            h,
            n,
            air: Vec::new(),
            first: Vec::new(),
        };
        for column in 0..n[0] * n[1] {
            c.first.push(c.air.len());
            c.fill(column, lo[2], hi[2]);
        }
        c.first.push(c.air.len());
        c
    }

    /// The stretches of air of one column, inside the height of the part.
    fn fill(&mut self, column: usize, base: f64, top: f64) {
        let mut at = base - self.h;
        let mut skins: Vec<End> = Vec::new();
        while skins.len() < 10_000 {
            let Some((t, k)) = self.mesh.hit(self.point(column, at), self.axes[2]) else {
                break;
            };
            skins.push((at + t, self.mesh.tris.get(k).map(|t| t.face)));
            at += t + 1e-6;
        }
        if skins.len() % 2 == 1 {
            skins.pop();
        }
        let mut from = (base, None);
        for pair in skins.chunks(2) {
            self.push(column, from, pair[0]);
            from = pair[1];
        }
        self.push(column, from, (top, None));
    }

    fn push(&mut self, column: usize, a: End, b: End) {
        if b.0 - a.0 > EPS {
            self.air.push(Air {
                column,
                lo: a.0,
                hi: b.0,
                ends: [a.1, b.1],
            });
        }
    }

    pub fn cell(&self, column: usize) -> [usize; 2] {
        [column / self.n[1], column % self.n[1]]
    }

    /// The point at height `z` of a column, which stands a little off the middle of its cell, so
    /// that no ray runs along a face of the part.
    pub fn point(&self, column: usize, z: f64) -> V {
        let c = self.cell(column);
        let off = [0.500_731, 0.500_457];
        let [x, y] = [0, 1].map(|k| self.lo[k] + (c[k] as f64 + off[k]) * self.h);
        let [u, v, w] = self.axes;
        add(add(scale(u, x), scale(v, y)), scale(w, z))
    }

    /// The stretches of the column beside this one, `side` being a step along the two axes.
    pub fn beside(&self, column: usize, side: [i64; 2]) -> std::ops::Range<usize> {
        let c = self.cell(column);
        let mut m = [0usize; 2];
        for k in 0..2 {
            let x = c[k] as i64 + side[k];
            if x < 0 || x >= self.n[k] as i64 {
                return 0..0;
            }
            m[k] = x as usize;
        }
        let j = m[0] * self.n[1] + m[1];
        self.first[j]..self.first[j + 1]
    }

    /// The direction of a step to the side.
    pub fn way(&self, side: [i64; 2]) -> V {
        let [u, v, _] = self.axes;
        add(scale(u, side[0] as f64), scale(v, side[1] as f64))
    }

    /// The wall within one step of `p` along `way`: its distance and its face.
    pub fn wall(&self, p: V, way: V) -> Option<End> {
        let (t, k) = self.mesh.hit(p, way)?;
        (t <= self.h).then(|| (t, self.mesh.tris.get(k).map(|t| t.face)))
    }

    /// For each line across the pull through `p`: is there metal on both sides?
    fn lines(&self, p: V) -> impl Iterator<Item = bool> + '_ {
        (0..LINES).map(move |k| {
            let a = k as f64 * PI / LINES as f64;
            let d = add(scale(self.axes[0], a.cos()), scale(self.axes[1], a.sin()));
            self.mesh.blocked(p, d) && self.mesh.blocked(p, scale(d, -1.0))
        })
    }

    /// The piece of a stretch that lies inside the part, if any. With metal above and below it is
    /// the whole stretch, when metal is on both sides along one line across the pull. A stretch
    /// that is open along the pull is inside up to its rim: the last height with metal all round.
    pub fn inside(&self, a: &Air) -> Option<(f64, f64)> {
        let deep = a.hi - a.lo;
        if a.is_trapped() {
            let between = |x: f64| {
                let p = self.point(a.column, a.lo + x * deep);
                self.lines(p).any(|x| x)
            };
            let found = [1.0 / 2.0, 1.0 / 6.0, 5.0 / 6.0].into_iter().any(between);
            return found.then_some((a.lo, a.hi));
        }
        let lo = match a.ends[0] {
            Some(_) => a.lo,
            None => self.rim(a, a.lo, 1.0)?,
        };
        let hi = match a.ends[1] {
            Some(_) => a.hi,
            None => self.rim(a, a.hi, -1.0)?,
        };
        (hi - lo > EPS).then_some((lo, hi))
    }

    /// The first height with metal all round, from the open end `from` in the direction `way`.
    fn rim(&self, a: &Air, from: f64, way: f64) -> Option<f64> {
        let steps = ((a.hi - a.lo) / self.h).ceil().clamp(1.0, HEIGHTS);
        let step = (a.hi - a.lo) / steps;
        let closed = |d: f64| self.lines(self.point(a.column, from + way * d)).all(|x| x);
        let mut closed_at = (0..steps as usize)
            .map(|k| (k as f64 + 0.5) * step)
            .find(|d| closed(*d))?;
        let mut open_at = (closed_at - step).max(0.0);
        for _ in 0..4 {
            let mid = (open_at + closed_at) / 2.0;
            if closed(mid) {
                closed_at = mid;
            } else {
                open_at = mid;
            }
        }
        Some(from + way * open_at)
    }
}
