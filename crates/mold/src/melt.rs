//! The way of the melt inside the part (MOLD-FLOW, CamCraftLabs#1471): from the gate through the
//! solid to every place, with length over wall added up piece by piece, the places that this way
//! reaches last, and where the fronts meet behind a hole (`melt_weld`). It is geometry and no flow
//! simulation: it knows no pressure and no cooling.
//! Provenance: our own code. The ratios of the pieces are added as M. Hansen describes it,
//! "Plastics Molding: The Path of Least Resistance", Medical Design Briefs, December 2014,
//! https://www.medicaldesignbriefs.com/component/content/article/21092; the way is a shortest
//! path (Dijkstra's method) on our own cells.

use crate::gate_place::WeldLine;
use crate::melt_grid::Cells;
use crate::mesh::{Tri, volume};
use crate::voxels::Item;
use machinability::geom::{self, Mesh, V, add, cross, dot, len, sample_surface, scale, sub, unit};
use std::collections::BinaryHeap;

/// At most this many places are named.
pub const PLACES: usize = 3;
/// A place counts as one of the last when its ratio is at least this share of the largest, and it
/// is this share of the longest way from the places named before it (our own choices).
const LAST: f64 = 0.8;
const APART: f64 = 0.25;
/// When more than this share of the surface has no cell in sight, walls are thinner than the cells
/// and the way is not given (our own choice).
const MISSED: f64 = 0.01;
pub(crate) const NONE: usize = usize::MAX;

/// Why the way inside the part is not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Miss {
    /// The mesh is open, or holds faces inside the part.
    Mesh,
    /// Walls thinner than the cells, or a second body that the melt does not reach.
    Thin,
    /// The gate is not on the part.
    Gate,
}

/// One place and the way to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub at: V,
    /// The length of the way, mm.
    pub length_mm: f64,
    /// Length over wall, added up over the pieces of the way.
    pub ratio: f64,
}

/// What the way inside the part gives.
#[derive(Debug, Clone)]
pub struct Melt {
    /// The places that are reached last, the last one first: one to `PLACES`.
    pub last: Vec<Place>,
    /// Where the fronts meet behind a hole that goes through the part along the pull.
    pub weld_lines: Vec<WeldLine>,
    /// The size of the cells, mm.
    pub cell_mm: f64,
}

/// The front from the gate, on the cells.
pub(crate) struct Front {
    /// Length over wall from the gate to each cell; infinite where the melt does not come.
    pub ratio: Vec<f64>,
    pub parent: Vec<usize>,
    /// The cells in the order in which the front reaches them.
    pub order: Vec<usize>,
}

/// The part as a mesh for rays; no triangle without an area.
fn mesh(tris: &[Tri]) -> Mesh {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let mut out = Vec::with_capacity(tris.len());
    for [a, b, c] in tris {
        let x = cross(sub(*b, *a), sub(*c, *a));
        let area = len(x) / 2.0;
        if area > 1e-12 {
            for p in [a, b, c] {
                lo = [0, 1, 2].map(|k| lo[k].min(p[k]));
                hi = [0, 1, 2].map(|k| hi[k].max(p[k]));
            }
            out.push(geom::Tri {
                a: *a,
                b: *b,
                c: *c,
                n: unit(x),
                face: 0,
                area,
            });
        }
    }
    if out.is_empty() {
        (lo, hi) = ([0.0; 3], [0.0; 3]);
    }
    Mesh {
        tris: out,
        lo,
        hi,
        index: Default::default(),
    }
}

/// The way of the melt from `gate` in a part with the nominal wall `wall`; `pull` is the way the
/// mold opens, along which a hole is looked for.
pub fn melt(tris: &[Tri], gate: V, wall: f64, pull: V) -> Result<Melt, Miss> {
    let body = Body::new(tris, wall)?;
    let front = body.front(gate)?;
    let last = body.last(&front, gate)?;
    Ok(Melt {
        weld_lines: crate::melt_weld::weld_lines(&body.cells, &front, pull),
        last,
        cell_mm: body.cells.h,
    })
}

/// Of the gates `a` and `b`, the one with the larger ratio to its last place; with the longer
/// straight line when the way inside the part is not known.
pub fn farther(tris: &[Tri], wall: f64, a: V, b: V) -> V {
    let body = Body::new(tris, wall);
    let ratio = |g: V| {
        let body = body.as_ref().ok()?;
        let last = body.last(&body.front(g).ok()?, g).ok()?;
        last.first().map(|p| p.ratio)
    };
    let farther = match (ratio(a), ratio(b)) {
        (Some(a), Some(b)) => b > a,
        _ => straight(tris, b) > straight(tris, a),
    };
    if farther { b } else { a }
}

/// The straight line from `gate` to the farthest point of the part, mm: also through the air.
pub fn straight(tris: &[Tri], gate: V) -> f64 {
    let points = tris.iter().flatten();
    points.map(|p| len(sub(*p, gate))).fold(0.0, f64::max)
}

struct Body {
    mesh: Mesh,
    cells: Cells,
}

impl Body {
    fn new(tris: &[Tri], wall: f64) -> Result<Body, Miss> {
        let mesh = mesh(tris);
        let cells = Cells::build(&mesh, volume(tris), wall).ok_or(Miss::Mesh)?;
        Ok(Body { mesh, cells })
    }

    /// True when the straight way from `a` to `b` stays inside the part.
    fn sees(&self, a: V, b: V) -> bool {
        let d = sub(b, a);
        let l = len(d);
        let near = 1e-6 + 1e-6 * l;
        l <= near
            || self
                .mesh
                .hit(a, scale(d, 1.0 / l))
                .is_none_or(|(t, _)| t >= l - near)
    }

    /// The inside cells that see `p`, a point on the surface, at most two cells away.
    fn seen_from(&self, p: V) -> Vec<(usize, f64)> {
        let mut near = self.cells.near(p, 2);
        near.retain(|(i, _)| self.sees(self.cells.centre(*i), p));
        near
    }

    fn front(&self, gate: V) -> Result<Front, Miss> {
        let c = &self.cells;
        let mut f = Front {
            ratio: vec![f64::INFINITY; c.count()],
            parent: vec![NONE; c.count()],
            order: Vec::with_capacity(c.count()),
        };
        let mut heap = BinaryHeap::new();
        for (i, d) in self.seen_from(gate) {
            f.ratio[i] = d / c.wall[i];
            heap.push(Item(f.ratio[i], i));
        }
        if heap.is_empty() {
            return Err(Miss::Gate);
        }
        let steps = steps();
        let mut done = vec![false; c.count()];
        while let Some(Item(r, i)) = heap.pop() {
            if std::mem::replace(&mut done[i], true) {
                continue;
            }
            f.order.push(i);
            for (hops, l) in &steps {
                let Some(j) = hop(c, i, hops).filter(|j| !done[*j]) else {
                    continue;
                };
                let rj = r + l * c.h * (1.0 / c.wall[i] + 1.0 / c.wall[j]) / 2.0;
                if rj < f.ratio[j] {
                    f.ratio[j] = rj;
                    f.parent[j] = i;
                    heap.push(Item(rj, j));
                }
            }
        }
        Ok(f)
    }

    /// The places that the front reaches last.
    fn last(&self, f: &Front, gate: V) -> Result<Vec<Place>, Miss> {
        let c = &self.cells;
        let mut places: Vec<(f64, V, usize)> = Vec::new();
        let (mut area, mut missed) = (0.0, 0.0);
        let points = sample_surface(&self.mesh, 3.0 * c.h);
        let corners = self.mesh.tris.iter().flat_map(|t| [t.a, t.b, t.c]);
        let mut corners: Vec<V> = corners.collect();
        corners.sort_by(|a, b| {
            let by = |k: usize| a[k].total_cmp(&b[k]);
            by(0).then(by(1)).then(by(2))
        });
        corners.dedup();
        let all = points.iter().map(|s| (s.p, s.w));
        for (p, w) in all.chain(corners.into_iter().map(|p| (p, 0.0))) {
            area += w;
            let mut near: Vec<(f64, usize)> = c
                .near(p, 2)
                .into_iter()
                .filter(|(i, _)| f.ratio[*i].is_finite())
                .map(|(i, d)| (f.ratio[i] + d / c.wall[i], i))
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            match near.iter().find(|(_, i)| self.sees(c.centre(*i), p)) {
                Some((r, i)) => places.push((*r, p, *i)),
                None => missed += w,
            }
        }
        if missed > MISSED * area {
            return Err(Miss::Thin);
        }
        places.sort_by(|a, b| b.0.total_cmp(&a.0));
        let most = places.first().ok_or(Miss::Thin)?.0;
        let mut out: Vec<Place> = Vec::new();
        for (r, p, i) in places {
            if r < LAST * most || out.len() == PLACES {
                break;
            }
            let apart = APART * out.first().map_or(0.0, |x| x.length_mm);
            let own = out.iter().all(|x| len(sub(x.at, p)) > apart);
            if own && (out.is_empty() || self.ends_at(f, p)) {
                out.push(self.place(f, gate, p, i));
            }
        }
        out.sort_by(|a, b| b.ratio.total_cmp(&a.ratio));
        Ok(out)
    }

    /// True when the front goes no farther at `p`: no cell near it is later than the nearest one by
    /// more than half a cell.
    fn ends_at(&self, f: &Front, p: V) -> bool {
        let mut near = self.seen_from(p);
        near.retain(|(i, _)| f.ratio[*i].is_finite());
        let nearest = near.iter().min_by(|a, b| a.1.total_cmp(&b.1));
        nearest.is_some_and(|(i, _)| {
            let most = f.ratio[*i] + 0.5 * self.cells.h / self.cells.wall[*i];
            near.iter().all(|(j, _)| f.ratio[*j] <= most)
        })
    }

    /// The way from the gate to `p` through the cell `i`, pulled straight where the part allows it
    /// and the sum gets no larger.
    fn place(&self, f: &Front, gate: V, p: V, i: usize) -> Place {
        let mut way = vec![p];
        let mut k = i;
        while k != NONE {
            way.push(self.cells.centre(k));
            k = f.parent[k];
        }
        way.push(gate);
        // The sums of the way from its start to each of its points.
        let mut sum = vec![0.0];
        for w in way.windows(2) {
            sum.push(sum[sum.len() - 1] + self.ratio(w[0], w[1]));
        }
        let (mut length_mm, mut ratio, mut a) = (0.0, 0.0, 0);
        while a + 1 < way.len() {
            let straight = |b: &usize| {
                let r = self.ratio(way[a], way[*b]);
                r <= (sum[*b] - sum[a]) * (1.0 + 1e-6) && self.sees(way[a], way[*b])
            };
            let b = (a + 2..way.len()).rev().find(straight).unwrap_or(a + 1);
            length_mm += len(sub(way[b], way[a]));
            ratio += self.ratio(way[a], way[b]);
            a = b;
        }
        Place {
            at: p,
            length_mm,
            ratio,
        }
    }

    /// Length over wall along the straight line from `a` to `b`, in pieces of at most half a cell.
    fn ratio(&self, a: V, b: V) -> f64 {
        let d = sub(b, a);
        let l = len(d);
        let n = ((2.0 * l / self.cells.h).ceil() as usize).max(1);
        let mut wall = f64::INFINITY;
        let mut out = 0.0;
        for k in 0..n {
            let q = add(a, scale(d, (k as f64 + 0.5) / n as f64));
            wall = self.cells.wall_at(q).unwrap_or(wall);
            out += l / n as f64 / wall;
        }
        out
    }
}

/// One hop to a neighbour, or two.
type Hops = ([i64; 3], Option<[i64; 3]>);

/// The steps from a cell with their lengths in cells: to its 26 neighbours, and to the cells two
/// away that no shorter step points at. With them a way is at most about 4 % too long before it is
/// pulled straight.
fn steps() -> Vec<(Hops, f64)> {
    let mut out = Vec::new();
    for x in -2..=2i64 {
        for y in -2..=2i64 {
            for z in -2..=2i64 {
                let o = [x, y, z];
                if o.iter().all(|v| v % 2 == 0) {
                    continue;
                }
                let l = dot(o.map(|v| v as f64), o.map(|v| v as f64)).sqrt();
                let half = o.map(|v| v / 2);
                let rest = [0, 1, 2].map(|k| o[k] - half[k]);
                let far = half != [0; 3];
                out.push((if far { (half, Some(rest)) } else { (o, None) }, l));
            }
        }
    }
    out
}

/// The cell that a step from `i` ends at. A long step passes between two cells: the way through
/// each of them must be inside the part.
fn hop(c: &Cells, i: usize, (one, two): &Hops) -> Option<usize> {
    let Some(two) = two else {
        return c.next(i, *one);
    };
    c.next(c.next(i, *two)?, *one)?;
    c.next(c.next(i, *one)?, *two)
}
