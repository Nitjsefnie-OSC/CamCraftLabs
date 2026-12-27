//! The cells inside the part for the way of the melt (`melt`), and the wall at each cell. Lines
//! through the cell centres in 13 directions are cut by the mesh; the wall at a cell is the
//! shortest piece of a line through it that ends on two faces that look away from each other, and
//! no more than the largest ball that fits there (`melt_ball`). The
//! lengths come from the mesh and not from the cells, so one cell across a wall is enough.
//! Provenance: our own geometry; no outside source.

use crate::melt_ball::diameters;
use machinability::geom::{Mesh, V, add, dot, scale, unit};

/// At most about this many cells inside the part, and in the box round it: our own choice, for the
/// time and the memory. A larger part gets larger cells.
const MOST_INSIDE: f64 = 30_000.0;
const MOST_IN_BOX: f64 = 600_000.0;
/// The cell is no smaller than this share of the nominal wall, and no larger than `COARSE` of it
/// unless the part is too large for that.
const FINE: f64 = 0.25;
const COARSE: f64 = 0.5;
/// The two faces of a wall look away from each other: the dot of their normals is under this (the
/// 0.7 of the wall measure of the part check).
const OPPOSED: f64 = -0.7;
/// The share of the lines that may miss a face, at an edge of the mesh (our own choice).
const BROKEN: f64 = 0.01;
const NONE: u32 = u32::MAX;

/// One direction and its opposite of each pair among the 26 neighbours.
const WAYS: [[i64; 3]; 13] = [
    [0, 0, 1],
    [0, 1, 0],
    [1, 0, 0],
    [0, 1, 1],
    [0, 1, -1],
    [1, 0, 1],
    [1, 0, -1],
    [1, 1, 0],
    [1, -1, 0],
    [1, 1, 1],
    [1, 1, -1],
    [1, -1, 1],
    [1, -1, -1],
];

/// A piece of a line inside the part: where it starts and ends, and the triangles there.
type Piece = (f64, f64, usize, usize);

/// The cells whose centre is inside the part, with the wall at each.
pub struct Cells {
    lo: V,
    pub h: f64,
    pub n: [usize; 3],
    /// The number of each cell of the box among the inside cells, or `NONE`.
    id: Vec<u32>,
    pub at: Vec<[usize; 3]>,
    pub wall: Vec<f64>,
    /// For each inside cell a bit for each of `WAYS`: set when the line to the next cell that way
    /// stays inside the part, so that no way jumps over a slit narrower than a cell.
    joined: Vec<u16>,
}

impl Cells {
    /// The cells of a part with the volume `volume` and the nominal wall `wall`; None when no cell
    /// is inside, or when the mesh is open or holds faces inside the part.
    pub fn build(mesh: &Mesh, volume: f64, wall: f64) -> Option<Cells> {
        let d = [0, 1, 2].map(|k| (mesh.hi[k] - mesh.lo[k]).max(1e-6));
        let least = (volume / MOST_INSIDE)
            .cbrt()
            .max((d.iter().product::<f64>() / MOST_IN_BOX).cbrt());
        let h = least.max(FINE * wall).min(least.max(COARSE * wall));
        if !(h.is_finite() && h > 0.0) {
            return None;
        }
        // The cells fill the box evenly, half a cell from each side, and lie a little off the
        // middle so that no line runs along an edge of the mesh.
        let n = d.map(|x| ((x / h).ceil() as usize).max(1));
        let slack = [0, 1, 2].map(|k| (n[k] as f64 * h - d[k]) / 2.0);
        let off = [0.000_731, 0.000_457, 0.000_613];
        let lo = [0, 1, 2].map(|k| mesh.lo[k] - slack[k] + off[k] * h);
        let mut c = Cells {
            lo,
            h,
            n,
            id: vec![NONE; n[0] * n[1] * n[2]],
            at: Vec::new(),
            wall: Vec::new(),
            joined: Vec::new(),
        };
        if !c.fill(mesh) || c.at.is_empty() {
            return None;
        }
        // At the root of a rib the lines run up the rib: no wall is thicker than the ball there.
        let balls = diameters(mesh, &c);
        for (wall, most) in c.wall.iter_mut().zip(balls) {
            *wall = wall.min(most * (1.0 + 1e-6));
        }
        Some(c)
    }

    pub fn count(&self) -> usize {
        self.at.len()
    }

    fn centre_of(&self, c: [usize; 3]) -> V {
        [0, 1, 2].map(|k| self.lo[k] + (c[k] as f64 + 0.5) * self.h)
    }

    pub fn centre(&self, i: usize) -> V {
        self.centre_of(self.at[i])
    }

    /// The inside cell at `c` moved by `o`.
    pub fn moved(&self, c: [usize; 3], o: [i64; 3]) -> Option<usize> {
        let mut m = [0usize; 3];
        for k in 0..3 {
            m[k] = usize::try_from(c[k] as i64 + o[k])
                .ok()
                .filter(|x| *x < self.n[k])?;
        }
        let id = self.id[(m[0] * self.n[1] + m[1]) * self.n[2] + m[2]];
        (id != NONE).then_some(id as usize)
    }

    /// The inside cell next to the cell `i` in the direction `o` (one of the 26), when the straight
    /// line to it stays inside the part.
    pub fn next(&self, i: usize, o: [i64; 3]) -> Option<usize> {
        let j = self.moved(self.at[i], o)?;
        let back = o.map(|x| -x);
        let (from, w) = match WAYS.iter().position(|w| *w == o) {
            Some(w) => (i, w),
            None => (j, WAYS.iter().position(|w| *w == back)?),
        };
        (self.joined[from] & (1 << w) != 0).then_some(j)
    }

    /// The box cell that holds `p`, moved to the edge of the box when `p` is outside it.
    pub fn cell(&self, p: V) -> [usize; 3] {
        [0, 1, 2].map(|k| (((p[k] - self.lo[k]) / self.h).max(0.0) as usize).min(self.n[k] - 1))
    }

    /// The wall at `p`: that of the inside cell that holds it, or of the nearest one next to it.
    pub fn wall_at(&self, p: V) -> Option<f64> {
        let c = self.cell(p);
        if let Some(i) = self.moved(c, [0; 3]) {
            return Some(self.wall[i]);
        }
        self.near(p, 1)
            .into_iter()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| self.wall[i])
    }

    /// The inside cells at most `r` cells from the one that holds `p`, with their distance to it.
    pub fn near(&self, p: V, r: i64) -> Vec<(usize, f64)> {
        let c = self.cell(p);
        let mut out = Vec::new();
        for x in -r..=r {
            for y in -r..=r {
                for z in -r..=r {
                    if let Some(i) = self.moved(c, [x, y, z]) {
                        let q = self.centre(i);
                        let d = [0, 1, 2].map(|k| q[k] - p[k]);
                        out.push((i, dot(d, d).sqrt()));
                    }
                }
            }
        }
        out
    }

    /// Finds the inside cells from the lines along Z, then the wall of each from all lines. False
    /// when more than `BROKEN` of the lines do not go in and out in turn.
    fn fill(&mut self, mesh: &Mesh) -> bool {
        let mut best: Vec<Ends> = Vec::new();
        let (mut lines, mut broken) = (0usize, 0usize);
        for (w, way) in WAYS.iter().enumerate() {
            let step = (way.iter().map(|x| x * x).sum::<i64>() as f64).sqrt() * self.h;
            let dir = unit(way.map(|x| x as f64));
            for start in self.starts(*way) {
                let from = self.centre_of(start);
                let cells = self.along(start, *way);
                let back = 2.0 * step;
                let (pieces, whole) =
                    pieces(mesh, add(from, scale(dir, -back)), dir, cells.len(), step);
                lines += usize::from(!pieces.is_empty() || !whole);
                broken += usize::from(!whole);
                let mut k = 0;
                // The last inside cell of the line, with its place on the line and its piece.
                let mut last = None;
                for (s, c) in cells.iter().enumerate() {
                    let at = back + s as f64 * step;
                    while pieces.get(k).is_some_and(|p| p.1 <= at) {
                        k += 1;
                    }
                    let Some(p) = pieces.get(k).filter(|p| p.0 < at) else {
                        continue;
                    };
                    let slot = (c[0] * self.n[1] + c[1]) * self.n[2] + c[2];
                    if w == 0 {
                        self.id[slot] = self.at.len() as u32;
                        self.at.push(*c);
                        self.joined.push(0);
                        best.push(Ends::default());
                    }
                    let i = self.id[slot] as usize;
                    let Some(b) = best.get_mut(i) else {
                        continue;
                    };
                    if let Some((j, before, piece)) = last
                        && before + 1 == s
                        && piece == k
                    {
                        let bits: &mut u16 = &mut self.joined[j];
                        *bits |= 1 << w;
                    }
                    last = Some((i, s, k));
                    let (n0, n1) = (mesh.tris[p.2].n, mesh.tris[p.3].n);
                    if dot(n0, n1) <= OPPOSED {
                        b.wall = b.wall.min(p.1 - p.0);
                    }
                    b.meet(at - p.0, n0);
                    b.meet(p.1 - at, n1);
                }
            }
        }
        self.wall = best
            .iter()
            .enumerate()
            .map(|(i, b)| b.square(mesh, self.centre(i)))
            .collect();
        self.spread();
        broken as f64 <= BROKEN * lines as f64
    }

    /// The first cell of each line of cells in the direction `way`.
    fn starts(&self, way: [i64; 3]) -> Vec<[usize; 3]> {
        let first =
            |k: usize, c: usize| (way[k] > 0 && c == 0) || (way[k] < 0 && c + 1 == self.n[k]);
        let mut out = Vec::new();
        for x in 0..self.n[0] {
            for y in 0..self.n[1] {
                let side = first(0, x) || first(1, y);
                out.extend(
                    (0..self.n[2])
                        .filter(|z| side || first(2, *z))
                        .map(|z| [x, y, z]),
                );
            }
        }
        out
    }

    fn along(&self, start: [usize; 3], way: [i64; 3]) -> Vec<[usize; 3]> {
        let mut out = vec![start];
        let mut c = start.map(|x| x as i64);
        loop {
            for k in 0..3 {
                c[k] += way[k];
                if c[k] < 0 || c[k] >= self.n[k] as i64 {
                    return out;
                }
            }
            out.push(c.map(|x| x as usize));
        }
    }

    /// A cell without a wall of its own (the tip of an edge) takes the one of its neighbours.
    fn spread(&mut self) {
        loop {
            let mut found = Vec::new();
            for i in (0..self.count()).filter(|&i| !self.wall[i].is_finite()) {
                let next = WAYS
                    .iter()
                    .flat_map(|w| [*w, w.map(|x| -x)])
                    .filter_map(|o| self.moved(self.at[i], o))
                    .map(|j| self.wall[j])
                    .fold(f64::INFINITY, f64::min);
                if next.is_finite() {
                    found.push((i, next));
                }
            }
            if found.is_empty() {
                break;
            }
            for (i, w) in found {
                self.wall[i] = w;
            }
        }
    }
}

/// What the lines through one cell found: the shortest piece between two faces that look away from
/// each other, and the two nearest faces that look in different directions.
#[derive(Clone, Copy)]
struct Ends {
    wall: f64,
    near: [(f64, V); 2],
}

impl Default for Ends {
    fn default() -> Ends {
        Ends {
            wall: f64::INFINITY,
            near: [(f64::INFINITY, [0.0; 3]); 2],
        }
    }
}

impl Ends {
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
    /// wall, which the 13 directions cut at a slant.
    fn square(&self, mesh: &Mesh, p: V) -> f64 {
        let mut wall = self.wall;
        for (d, n) in self.near {
            // Along an axis the lines have measured it.
            if !d.is_finite() || n.iter().any(|x| x.abs() > 1.0 - 1e-9) {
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
