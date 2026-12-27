//! Lines through the cell centres in 13 directions, cut by the mesh (`melt_grid`): which cells are
//! inside the part, and the wall at each. A cell whose centre is outside still gets a place in the
//! part when a thin piece of the part passes through it: a wall that leans, about as thick as a
//! cell, would have gaps with the centres alone.
//! Provenance: our own geometry; no outside source.

use crate::melt_grid::{Cells, NONE, WAYS};
use machinability::geom::{Mesh, V, add, dot, scale, unit};
use std::collections::BTreeMap;

/// The two faces of a wall look away from each other: the dot of their normals is under this (the
/// 0.7 of the wall measure of the part check).
const OPPOSED: f64 = -0.7;
/// The share of the lines that may miss a face, at an edge of the mesh (our own choice).
const BROKEN: f64 = 0.01;
/// A piece shorter than this share of a cell gives no place (our own choice, above the rounding).
const LEAST: f64 = 1e-3;

/// A piece of a line inside the part: where it starts and ends, and the triangles there.
type Piece = (f64, f64, usize, usize);

/// A place in a cell whose centre is outside the part: the middle of the longest piece in the cell.
struct Spot {
    long: f64,
    cell: [usize; 3],
    at: V,
    ends: Ends,
}

/// Finds the cells of the part, their walls, and which neighbours the lines join. False when more
/// than `BROKEN` of the lines do not go in and out in turn.
pub(crate) fn fill(c: &mut Cells, mesh: &Mesh) -> bool {
    let mut best: Vec<Ends> = Vec::new();
    let mut spots: BTreeMap<usize, Spot> = BTreeMap::new();
    let (mut lines, mut broken) = (0usize, 0usize);
    for (w, way) in WAYS.iter().enumerate() {
        let step = (way.iter().map(|x| x * x).sum::<i64>() as f64).sqrt() * c.h;
        let dir = unit(way.map(|x| x as f64));
        for start in starts(c, *way) {
            let from = c.centre_of(start);
            let cells = along(c, start, *way);
            let back = 2.0 * step;
            let origin = add(from, scale(dir, -back));
            let (pieces, whole) = pieces(mesh, origin, dir, cells.len(), step);
            lines += usize::from(!pieces.is_empty() || !whole);
            broken += usize::from(!whole);
            if w < 3 {
                c.depth[w].push(pieces.iter().map(|p| p.1 - p.0).sum());
            }
            for p in &pieces {
                thin(c, mesh, &mut spots, &cells, (p, origin, dir), (back, step));
            }
            let mut k = 0;
            // The last inside cell of the line, with its place on the line and its piece.
            let mut last = None;
            for (s, cell) in cells.iter().enumerate() {
                let at = back + s as f64 * step;
                while pieces.get(k).is_some_and(|p| p.1 <= at) {
                    k += 1;
                }
                let Some(p) = pieces.get(k).filter(|p| p.0 < at) else {
                    continue;
                };
                let slot = c.slot(*cell);
                if w == 0 {
                    c.id[slot] = c.at.len() as u32;
                    c.at.push(*cell);
                    c.place.push(c.centre_of(*cell));
                    c.joined.push(0);
                    best.push(Ends::default());
                }
                let i = c.id[slot] as usize;
                let Some(b) = best.get_mut(i) else {
                    continue;
                };
                if let Some((j, before, piece)) = last
                    && before + 1 == s
                    && piece == k
                {
                    let bits: &mut u16 = &mut c.joined[j];
                    *bits |= 1 << w;
                }
                last = Some((i, s, k));
                b.take(mesh, p, at);
            }
        }
    }
    c.centres = c.at.len();
    for (slot, s) in spots {
        if c.id[slot] == NONE {
            c.id[slot] = c.at.len() as u32;
            c.at.push(s.cell);
            c.place.push(s.at);
            c.joined.push(0);
            best.push(s.ends);
        }
    }
    let measured = |(i, b): (usize, &Ends)| b.square(mesh, c.place[i], i >= c.centres);
    c.wall = best.iter().enumerate().map(measured).collect();
    c.side = best.iter().map(|b| b.side).collect();
    broken as f64 <= BROKEN * lines as f64
}

/// Gives the cells that the piece `p` passes a place in it, when it is so short that at most one
/// centre lies on it. A longer piece has cells enough.
fn thin(
    c: &Cells,
    mesh: &Mesh,
    spots: &mut BTreeMap<usize, Spot>,
    cells: &[[usize; 3]],
    (p, origin, dir): (&Piece, V, V),
    (back, step): (f64, f64),
) {
    let (a, b) = ((p.0 - back) / step, (p.1 - back) / step);
    if b.floor() - a.ceil() >= 1.0 {
        return;
    }
    let first = (a + 0.5).floor().max(0.0) as usize;
    for (s, cell) in cells.iter().enumerate().skip(first) {
        let s = s as f64;
        if s - 0.5 >= b {
            break;
        }
        let (lo, hi) = (a.max(s - 0.5), b.min(s + 0.5));
        let long = (hi - lo) * step;
        if long < LEAST * c.h || (a < s && s < b) {
            continue;
        }
        let slot = c.slot(*cell);
        if spots.get(&slot).is_none_or(|x| long > x.long + 1e-9) {
            let at = back + (lo + hi) / 2.0 * step;
            let mut ends = Ends::default();
            ends.take(mesh, p, at);
            let at = add(origin, scale(dir, at));
            let cell = *cell;
            spots.insert(
                slot,
                Spot {
                    long,
                    cell,
                    at,
                    ends,
                },
            );
        }
    }
}

/// The first cell of each line of cells in the direction `way`.
fn starts(c: &Cells, way: [i64; 3]) -> Vec<[usize; 3]> {
    let first = |k: usize, x: usize| (way[k] > 0 && x == 0) || (way[k] < 0 && x + 1 == c.n[k]);
    let mut out = Vec::new();
    for x in 0..c.n[0] {
        for y in 0..c.n[1] {
            let side = first(0, x) || first(1, y);
            out.extend(
                (0..c.n[2])
                    .filter(|z| side || first(2, *z))
                    .map(|z| [x, y, z]),
            );
        }
    }
    out
}

fn along(grid: &Cells, start: [usize; 3], way: [i64; 3]) -> Vec<[usize; 3]> {
    let mut out = vec![start];
    let mut c = start.map(|x| x as i64);
    loop {
        for k in 0..3 {
            c[k] += way[k];
            if c[k] < 0 || c[k] >= grid.n[k] as i64 {
                return out;
            }
        }
        out.push(c.map(|x| x as usize));
    }
}

/// What the lines through one cell found: the shortest piece between two faces that look away from
/// each other, the normal of a face at its end, and the two nearest faces that look in different
/// directions.
#[derive(Clone, Copy)]
struct Ends {
    wall: f64,
    side: V,
    near: [(f64, V); 2],
}

impl Default for Ends {
    fn default() -> Ends {
        Ends {
            wall: f64::INFINITY,
            side: [0.0; 3],
            near: [(f64::INFINITY, [0.0; 3]); 2],
        }
    }
}

impl Ends {
    /// The piece `p` of a line, seen from the place `at` on that line.
    fn take(&mut self, mesh: &Mesh, p: &Piece, at: f64) {
        let (n0, n1) = (mesh.tris[p.2].n, mesh.tris[p.3].n);
        if dot(n0, n1) <= OPPOSED && p.1 - p.0 < self.wall {
            (self.wall, self.side) = (p.1 - p.0, n0);
        }
        self.meet(at - p.0, n0);
        self.meet(p.1 - at, n1);
    }

    /// A face with the normal `n`, `d` mm away along a line. Two faces of one wall count as one.
    fn meet(&mut self, d: f64, n: V) {
        let same = |m: V| dot(m, n).abs() > 0.9;
        let [a, b] = self.near;
        if d < a.0 {
            self.near = [(d, n), if same(a.1) { b } else { a }];
        } else if d < b.0 && !same(a.1) {
            self.near[1] = (d, n);
        }
    }

    /// The wall at `p`, measured again square to the nearest faces: exact on a sloped or round
    /// wall, which the 13 directions cut at a slant. `every`: also along an axis, where the lines
    /// have measured the wall at a centre, but not at another place in the cell.
    fn square(&self, mesh: &Mesh, p: V, every: bool) -> f64 {
        let mut wall = self.wall;
        for (d, n) in self.near {
            if !d.is_finite() || (!every && n.iter().any(|x| x.abs() > 1.0 - 1e-9)) {
                continue;
            }
            if let (Some((a, i)), Some((b, j))) = (mesh.hit(p, n), mesh.hit(p, scale(n, -1.0)))
                && dot(mesh.tris[i].n, mesh.tris[j].n) <= OPPOSED
            {
                wall = wall.min(a + b);
            }
        }
        wall
    }
}

/// The pieces of the line from `o` along `d` inside the part, up to past its last of `cells`; false when it
/// does not go in and out in turn.
fn pieces(mesh: &Mesh, o: V, d: V, cells: usize, step: f64) -> (Vec<Piece>, bool) {
    let end = (cells + 3) as f64 * step;
    let (mut out, mut open, mut at) = (Vec::new(), None, 0.0);
    let mut whole = true;
    while at < end {
        let Some((t, i)) = mesh.hit(add(o, scale(d, at)), d) else {
            break;
        };
        let s = at + t;
        // Against the outward normal the line goes in, with it the line goes out.
        if dot(mesh.tris[i].n, d) < 0.0 {
            whole &= open.is_none();
            open = open.or(Some((s, i)));
        } else if let Some((from, j)) = open.take() {
            out.push((from, s, j, i));
        } else {
            whole = false;
        }
        at = s + 1e-6;
    }
    (out, whole && open.is_none())
}
