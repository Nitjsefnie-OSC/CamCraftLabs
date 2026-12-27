//! The cells inside the part for the way of the melt (`melt`), and the wall at each cell. Lines
//! through the cell centres in 13 directions are cut by the mesh; the wall at a cell is the
//! shortest piece of a line through it that ends on two faces that look away from each other, and
//! no more than the largest ball that fits there (`melt_ball`). The
//! lengths come from the mesh and not from the cells, so one cell across a wall is enough, and less
//! than one: a cell that a thin wall passes beside its centre has a place in that wall (`melt_fill`,
//! `melt_join`).
//! Provenance: our own geometry; no outside source.

use crate::melt_ball::diameters;
use machinability::geom::{Mesh, V, len, sub};
use std::collections::HashMap;

/// At most about this many cells inside the part, and in the box round it: our own choice, for the
/// time and the memory. A larger part gets larger cells.
const MOST_INSIDE: f64 = 30_000.0;
const MOST_IN_BOX: f64 = 600_000.0;
/// The cell is no smaller than this share of the nominal wall, and no larger than `COARSE` of it
/// unless the part is too large for that.
const FINE: f64 = 0.25;
const COARSE: f64 = 0.5;
pub(crate) const NONE: u32 = u32::MAX;

/// One direction and its opposite of each pair among the 26 neighbours.
pub(crate) const WAYS: [[i64; 3]; 13] = [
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

/// The cells that have a place inside the part, with the wall at each: first those whose centre is
/// inside, then those that a thin piece of the part passes beside the centre.
pub struct Cells {
    lo: V,
    pub h: f64,
    pub n: [usize; 3],
    /// The number of each cell of the box among the inside cells, or `NONE`.
    pub(crate) id: Vec<u32>,
    pub at: Vec<[usize; 3]>,
    /// The place of each inside cell: its centre, or a point of the thin piece in it.
    pub place: Vec<V>,
    /// How many cells have their centre inside.
    pub centres: usize,
    pub wall: Vec<f64>,
    /// The normal of a face of the wall at each cell.
    pub(crate) side: Vec<V>,
    /// For each inside cell a bit for each of `WAYS`: set when the line to the next cell that way
    /// stays inside the part, so that no way jumps over a slit narrower than a cell.
    pub(crate) joined: Vec<u16>,
    /// Where the way between two joined cells bends, in the fold of a thin wall.
    pub(crate) bends: HashMap<(usize, usize), V>,
    /// How much of the part each line along Z, Y and X holds, mm, in the order of the cells.
    pub(crate) depth: [Vec<f64>; 3],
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
            place: Vec::new(),
            centres: 0,
            wall: Vec::new(),
            side: Vec::new(),
            joined: Vec::new(),
            bends: HashMap::new(),
            depth: Default::default(),
        };
        if !crate::melt_fill::fill(&mut c, mesh) || c.at.is_empty() {
            return None;
        }
        c.spread();
        crate::melt_join::join(&mut c, mesh);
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

    pub(crate) fn centre_of(&self, c: [usize; 3]) -> V {
        [0, 1, 2].map(|k| self.lo[k] + (c[k] as f64 + 0.5) * self.h)
    }

    /// The number of the cell `c` in the box.
    pub(crate) fn slot(&self, c: [usize; 3]) -> usize {
        (c[0] * self.n[1] + c[1]) * self.n[2] + c[2]
    }

    /// Where the way between the neighbours `i` and `j` bends, when it is not straight.
    pub fn bend(&self, i: usize, j: usize) -> Option<V> {
        self.bends.get(&(i.min(j), i.max(j))).copied()
    }

    /// The inside cell at `c` moved by `o`.
    pub fn moved(&self, c: [usize; 3], o: [i64; 3]) -> Option<usize> {
        let mut m = [0usize; 3];
        for k in 0..3 {
            m[k] = usize::try_from(c[k] as i64 + o[k])
                .ok()
                .filter(|x| *x < self.n[k])?;
        }
        let id = self.id[self.slot(m)];
        (id != NONE).then_some(id as usize)
    }

    /// The inside cell next to the cell `i` in the direction `o` (one of the 26), when the straight
    /// way to it stays inside the part.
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
                        out.push((i, len(sub(self.place[i], p))));
                    }
                }
            }
        }
        out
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
