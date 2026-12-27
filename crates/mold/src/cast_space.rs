//! The spaces of a part that need a sand core (CamCraftLabs#1406).
//!
//! The air of the part is cut into columns along the pull (`cast_columns`). The stretches that lie
//! inside the part, joined where no wall is between them, are one space; it is a core when most
//! of it has metal above and below, so that neither half of the mold reaches it. Its openings are
//! where it leaves the part: there the sand of the mold can hold it.
//! Provenance: our own geometry.

use crate::cast_columns::{Columns, EPS};
use crate::topo::cluster;
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeSet;
use std::f64::consts::{PI, SQRT_2};

/// The share of a space that must have metal above and below (our own choice): less is a pocket
/// that a half of the mold fills, with a small undercut in it.
const TRAPPED: f64 = 1.0 / 3.0;
/// A space is a part of the mold, such as the one between two plates on an angle or on posts,
/// when it goes on under the metal outside it: over more than this share of its sides, into more
/// than this share of its volume (our own choice).
const GOES_ON: f64 = 0.25;
/// An opening smaller than this share of the core's largest one holds nothing (our own choice).
const OPENING: f64 = 0.1;
/// The width of a core is measured at about this many places.
const PLACES: usize = 150;
/// Lines through a place across the core, for its section there.
const ACROSS: usize = 36;
const SIDES: [[i64; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/// A space of the part that needs a core.
#[derive(Debug, Clone)]
pub struct Core {
    pub volume_mm3: f64,
    /// The middle of each opening and its area in mm2, the largest first.
    pub openings: Vec<(V, f64)>,
    /// The middle of the core.
    pub at: V,
    /// The point furthest from the openings.
    pub far: V,
    /// The diameter in mm of a round hole with the same section.
    pub width: f64,
    pub faces: Vec<usize>,
}

impl Core {
    /// True when the core reaches further in than its openings are wide. A shallower one sits in
    /// its print like a lid (our own choice).
    pub fn is_long(&self) -> bool {
        let area: f64 = self.openings.iter().map(|o| o.1).sum();
        area <= 0.0 || self.volume_mm3 / area > area.sqrt()
    }

    /// True when the middle of the core, where the metal lifts it, lies between two openings.
    pub fn is_held(&self) -> bool {
        let o = &self.openings;
        o.iter().enumerate().any(|(i, a)| {
            let mut rest = o.iter().skip(i + 1);
            rest.any(|b| dot(sub(a.0, self.at), sub(b.0, self.at)) < 0.0)
        })
    }
}

/// A piece of the outline of a space where it goes on into the open.
struct Way {
    cell: [usize; 2],
    z: (f64, f64),
    out: V,
    area: f64,
    at: V,
}

/// A stretch beside another: the heights that they share, and whether the space goes on there.
struct Beside {
    id: usize,
    z: (f64, f64),
    joined: bool,
}

struct Space<'a> {
    c: Columns<'a>,
    /// The piece of each stretch that is inside the part, once it is asked for.
    inside: Vec<Option<Option<(f64, f64)>>>,
}

impl Space<'_> {
    fn inside(&mut self, id: usize) -> Option<(f64, f64)> {
        if let Some(x) = self.inside[id] {
            return x;
        }
        let x = self.c.inside(&self.c.air[id]);
        self.inside[id] = Some(x);
        x
    }

    /// Where the stretch `id`, inside the part over the heights `z`, goes on to one side.
    fn beside(&mut self, id: usize, z: (f64, f64), side: [i64; 2]) -> Vec<Beside> {
        let column = self.c.air[id].column;
        let way = self.c.way(side);
        let mut out = Vec::new();
        for j in self.c.beside(column, side) {
            let a = (self.c.air[j].lo.max(z.0), self.c.air[j].hi.min(z.1));
            if a.1 - a.0 <= EPS {
                continue;
            }
            let shared = self
                .inside(j)
                .map(|b| (b.0.max(a.0), b.1.min(a.1)))
                .filter(|b| b.1 - b.0 > EPS);
            let pieces = match shared {
                Some(b) => vec![(b, true), ((a.0, b.0), false), ((b.1, a.1), false)],
                None => vec![(a, false)],
            };
            for (z, joined) in pieces {
                let free = |x: f64| {
                    let p = self.c.point(column, z.0 + x * (z.1 - z.0));
                    self.c.wall(p, way).is_none()
                };
                if z.1 - z.0 > EPS && [0.5, 0.1, 0.9].into_iter().any(free) {
                    out.push(Beside { id: j, z, joined });
                }
            }
        }
        out
    }

    /// The stretches of the space that `start` is in, and the share of it that has metal above
    /// and below.
    fn flood(&mut self, start: usize, seen: &mut [bool]) -> (Vec<usize>, f64) {
        seen[start] = true;
        let (mut ids, mut at) = (vec![start], 0);
        let (mut trapped, mut all) = (0.0, 0.0);
        while let Some(&id) = ids.get(at) {
            at += 1;
            let Some(z) = self.inside(id) else { continue };
            all += z.1 - z.0;
            if self.c.air[id].is_trapped() {
                trapped += z.1 - z.0;
            }
            for side in SIDES {
                for b in self.beside(id, z, side) {
                    if b.joined && !seen[b.id] {
                        seen[b.id] = true;
                        ids.push(b.id);
                    }
                }
            }
        }
        (ids, trapped / all)
    }

    /// The length of all stretches with metal above and below that `found` leads to outside the
    /// part, in mm.
    fn beyond(&mut self, mut found: BTreeSet<usize>) -> f64 {
        let mut ids: Vec<usize> = found.iter().copied().collect();
        let mut all = 0.0;
        while let Some(id) = ids.pop() {
            let z = (self.c.air[id].lo, self.c.air[id].hi);
            all += z.1 - z.0;
            for b in SIDES
                .map(|side| self.beside(id, z, side))
                .into_iter()
                .flatten()
            {
                let outside = !b.joined && self.c.air[b.id].is_trapped();
                if outside && found.insert(b.id) {
                    ids.push(b.id);
                }
            }
        }
        all
    }

    /// The core that fills the stretches `ids`; None when it is a part of the mold.
    fn core(&mut self, ids: &[usize]) -> Option<Core> {
        let (h, pull) = (self.c.h, self.c.axes[2]);
        let (mut ways, mut faces) = (Vec::new(), BTreeSet::new());
        let (mut volume, mut sum) = (0.0, [0.0; 3]);
        let (mut sides, mut open) = (0.0, 0.0);
        // The stretches beside the space that have metal above and below, but are not in it.
        let mut under = BTreeSet::new();
        let mut points = Vec::new();
        for &id in ids {
            let Some(z) = self.inside(id) else { continue };
            let a = self.c.air[id].clone();
            let cell = self.c.cell(a.column);
            let p = self.c.point(a.column, (z.0 + z.1) / 2.0);
            // The width of the cell on each axis, up to the walls beside it.
            let mut wide = [0.0; 2];
            for side in SIDES {
                let out = self.c.way(side);
                let wall = self.c.wall(p, out);
                wide[usize::from(side[0] == 0)] += wall.map_or(h / 2.0, |w| w.0);
                faces.extend(wall.and_then(|w| w.1));
                sides += z.1 - z.0;
                for b in self.beside(id, z, side).into_iter().filter(|b| !b.joined) {
                    if self.c.air[b.id].is_trapped() {
                        open += b.z.1 - b.z.0;
                        under.insert(b.id);
                    }
                    ways.push(Way {
                        cell,
                        z: b.z,
                        out,
                        area: (b.z.1 - b.z.0) * h,
                        at: self.c.point(a.column, (b.z.0 + b.z.1) / 2.0),
                    });
                }
                // Between two cells of the same space there is no side.
                for b in self.beside(id, z, side).into_iter().filter(|b| b.joined) {
                    sides -= b.z.1 - b.z.0;
                }
            }
            for (end, z, out) in [(a.ends[0], z.0, scale(pull, -1.0)), (a.ends[1], z.1, pull)] {
                faces.extend(end);
                if end.is_none() {
                    ways.push(Way {
                        cell,
                        z: (z, z),
                        out,
                        area: h * h,
                        at: self.c.point(a.column, z),
                    });
                }
            }
            let v = (z.1 - z.0) * wide[0] * wide[1];
            volume += v;
            sum = add(sum, scale(p, v));
            points.push(p);
        }
        let beyond = self.beyond(under) * h * h;
        if volume <= 0.0 || (open > GOES_ON * sides && beyond > GOES_ON * volume) {
            return None;
        }
        let at = scale(sum, 1.0 / volume);
        let openings = openings(&ways, h);
        let gap = |p: V| {
            let all = openings.iter().map(|o| len(sub(p, o.0)));
            all.fold(f64::INFINITY, f64::min)
        };
        let far = points
            .iter()
            .copied()
            .max_by(|a, b| gap(*a).total_cmp(&gap(*b)))
            .unwrap_or(at);
        Some(Core {
            volume_mm3: volume,
            width: width(&self.c, &points),
            openings,
            at,
            far,
            faces: faces.into_iter().collect(),
        })
    }
}

/// The openings that the pieces `ways` make up, the largest first.
fn openings(ways: &[Way], h: f64) -> Vec<(V, f64)> {
    // Two pieces are of one opening when they touch and do not look opposite ways.
    let one = |i: usize, j: usize| {
        let (a, b) = (&ways[i], &ways[j]);
        (0..2).all(|k| a.cell[k].abs_diff(b.cell[k]) <= 1)
            && a.z.0 <= b.z.1 + h
            && b.z.0 <= a.z.1 + h
            && dot(a.out, b.out) > -0.5
    };
    let mut out: Vec<(V, f64)> = cluster(ways.len(), one)
        .into_iter()
        .map(|g| {
            let (mut all, mut across, mut at) = (0.0, [0.0; 3], [0.0; 3]);
            for w in g.iter().map(|&k| &ways[k]) {
                all += w.area;
                across = add(across, scale(w.out, w.area));
                at = add(at, scale(w.at, w.area));
            }
            // A slanted opening is a stair of cells: its area is that of the straight way across.
            (scale(at, 1.0 / all), len(across).max(all / SQRT_2))
        })
        .collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    let least = out.first().map_or(0.0, |o| OPENING * o.1);
    out.retain(|o| o.1 >= least);
    out
}

/// How wide a core is. At a point it is the section square to the longest line through the point,
/// as the diameter of a round hole of the same area, and at least half of the longest line in
/// that section, so that a flat core is not taken for a hole. The median of the points counts.
fn width(c: &Columns, points: &[V]) -> f64 {
    let most = len(sub(c.mesh.hi, c.mesh.lo));
    let reach = |p: V, d: V| c.mesh.hit(p, d).map_or(most, |(t, _)| t);
    let [u, v, w] = c.axes;
    let turn = |a: V, b: V, x: f64| add(scale(a, x.cos()), scale(b, x.sin()));
    // Directions spread evenly over half a ball (a golden spiral), and the three axes.
    let golden = PI * (3.0 - 5.0_f64.sqrt());
    let mut lines = vec![u, v, w];
    lines.extend((0..100).map(|k| {
        let z = (k as f64 + 0.5) / 100.0;
        let flat = turn(u, v, golden * k as f64);
        add(scale(flat, (1.0 - z * z).sqrt()), scale(w, z))
    }));
    let at = |p: V| {
        let line = |d: V| reach(p, d) + reach(p, scale(d, -1.0));
        let along = lines
            .iter()
            .map(|&d| (line(d), d))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(w, |x| x.1);
        // The axis that lies least along the line gives a direction square to it.
        let least = c.axes.into_iter().min_by(|a, b| {
            let lean = |x: V| dot(x, along).abs();
            lean(*a).total_cmp(&lean(*b))
        });
        let a = unit(cross(along, least.unwrap_or(u)));
        let b = cross(along, a);
        let step = PI / ACROSS as f64;
        let (mut area, mut longest) = (0.0, 0.0_f64);
        for k in 0..ACROSS {
            let d = turn(a, b, (k as f64 + 0.37) * step);
            let (r, s) = (reach(p, d), reach(p, scale(d, -1.0)));
            area += (r * r + s * s) / 2.0 * step;
            longest = longest.max(r + s);
        }
        (4.0 * area / PI).sqrt().max(longest / 2.0)
    };
    let step = points.len().div_ceil(PLACES).max(1);
    let mut all: Vec<f64> = points.iter().step_by(step).map(|&p| at(p)).collect();
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

/// The spaces of the part that need a core, along the unit vector `pull`.
pub fn cores(mesh: &Mesh, pull: V) -> Vec<Core> {
    let c = Columns::build(mesh, pull);
    let n = c.air.len();
    let mut s = Space {
        c,
        inside: vec![None; n],
    };
    let mut seen = vec![false; n];
    let mut out = Vec::new();
    for start in 0..n {
        if seen[start] || !s.c.air[start].is_trapped() || s.inside(start).is_none() {
            continue;
        }
        let (ids, trapped) = s.flood(start, &mut seen);
        if trapped > TRAPPED {
            out.extend(s.core(&ids));
        }
    }
    out
}
