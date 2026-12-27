//! The places that the melt reaches last (`melt`), and the check that the cells follow the whole
//! part: every face is reached, in every body, and no way to a face makes a detour that the face
//! itself does not make. A part that fails the check has no way inside it, so its ratio comes from
//! the straight line, with a note.
//! Provenance: our own code.

use crate::melt::{Body, Front, Miss, PLACES, Place};
use crate::melt_join::sees;
use machinability::geom::{Tri, V, add, dot, len, scale, sub};
use std::collections::HashMap;

/// A place counts as one of the last when its ratio is at least this share of the largest, and it
/// is this share of the longest way from the places named before it (our own choices).
const LAST: f64 = 0.8;
const APART: f64 = 0.25;
/// The ways over the cells are up to about 8 % too long before they are pulled straight. So the
/// places with at least this share of the largest sum are pulled straight, at most `TRIED` of them,
/// and the largest one is the last (our own choices).
const CLOSE: f64 = 0.9;
const TRIED: usize = 40;
/// The points on a face are this many cells apart. A face with no side longer than `SMALL` cells
/// has only its corners, when the front reaches them all (our own choices).
const SPACING: f64 = 3.0;
const SMALL: f64 = 2.0;
/// An edge is sharp when the dot of the normals of its two faces is under this (our own choice).
const SHARP: f64 = 0.9;
/// Between two points of one flat face the sums differ by no more than the way along the face,
/// this much longer for the cells, and `ENDS` cells for the two ends (our own choices). A larger
/// step is a gap between the cells.
const LONGER: f64 = 1.1;
const ENDS: f64 = 4.0;

/// A point of the surface that the front reaches, with the sum there and the cell that it comes from.
#[derive(Clone, Copy)]
struct Seen {
    at: V,
    ratio: f64,
    cell: usize,
}

impl Body {
    /// The places that the front reaches last.
    pub fn last(&self, f: &Front, gate: V) -> Result<Vec<Place>, Miss> {
        let mut seen = self.surface(f).ok_or(Miss::Thin)?;
        seen.sort_by(|a, b| b.ratio.total_cmp(&a.ratio));
        let most = seen.first().ok_or(Miss::Thin)?.ratio;
        // Pulled straight: places all over the part first, then those round the largest one.
        let far = SPACING * self.cells.h;
        let mut tried: Vec<Seen> = Vec::new();
        for s in seen.iter().take_while(|s| s.ratio >= CLOSE * most) {
            if tried.len() < TRIED && tried.iter().all(|x| len(sub(x.at, s.at)) > far) {
                tried.push(*s);
            }
        }
        let largest = |list: &[Seen]| {
            let pulled = list.iter().map(|s| self.place(f, gate, s.at, s.cell));
            pulled.max_by(|a, b| a.ratio.total_cmp(&b.ratio))
        };
        let found = largest(&tried).ok_or(Miss::Thin)?;
        let round = seen.iter().filter(|s| s.ratio >= CLOSE * most);
        let round = round.filter(|s| len(sub(s.at, found.at)) <= 2.0 * far);
        let round: Vec<Seen> = round.take(TRIED).copied().collect();
        let last = largest(&round).filter(|p| p.ratio > found.ratio);
        let mut out = vec![last.unwrap_or(found)];
        let apart = APART * out[0].length_mm;
        for s in seen.iter().take_while(|s| s.ratio >= LAST * most) {
            if out.len() == PLACES {
                break;
            }
            if out.iter().all(|x| len(sub(x.at, s.at)) > apart) && self.ends_at(f, s.at) {
                out.push(self.place(f, gate, s.at, s.cell));
            }
        }
        out.sort_by(|a, b| b.ratio.total_cmp(&a.ratio));
        Ok(out)
    }

    /// Points of every face and all corners, as the front reaches them; None when the cells do not
    /// follow the whole part.
    fn surface(&self, f: &Front) -> Option<Vec<Seen>> {
        let tris = &self.mesh.tris;
        // The corners that lie on one another are one.
        let mut number: HashMap<[i64; 3], usize> = HashMap::new();
        let mut corners: Vec<Option<Seen>> = Vec::new();
        let mut of: Vec<[usize; 3]> = Vec::with_capacity(tris.len());
        for t in tris {
            of.push([t.a, t.b, t.c].map(|p| {
                let key = p.map(|x| (x * 1e5).round() as i64);
                *number.entry(key).or_insert_with(|| {
                    corners.push(self.arrival(f, p));
                    corners.len() - 1
                })
            }));
        }
        // A corner is reached itself, or close to it on one of its faces.
        let mut reached: Vec<bool> = corners.iter().map(Option::is_some).collect();
        for (t, k) in tris.iter().zip(&of) {
            for (p, k) in [t.a, t.b, t.c].into_iter().zip(k) {
                reached[*k] = reached[*k] || self.close(f, t, p);
            }
        }
        if reached.contains(&false) {
            return None;
        }
        let mut body = Groups::new(corners.len());
        for [a, b, c] in &of {
            body.join(*a, *b);
            body.join(*b, *c);
        }
        let mut whole = vec![false; corners.len()];
        for k in (0..corners.len()).filter(|k| corners[*k].is_some()) {
            whole[body.of(k)] = true;
        }
        let mut out: Vec<Seen> = corners.iter().flatten().copied().collect();
        for (t, k) in tris.iter().zip(&of) {
            let near: Vec<Seen> = k.iter().filter_map(|k| corners[*k]).collect();
            let sides = [sub(t.b, t.a), sub(t.c, t.b), sub(t.a, t.c)];
            let small = sides.iter().all(|d| len(*d) <= SMALL * self.cells.h);
            if small && near.len() == 3 {
                if !self.even(&near[0], &near[1]) || !self.even(&near[1], &near[2]) {
                    return None;
                }
                continue;
            }
            let mut before: Option<Seen> = None;
            for p in points(t, SPACING * self.cells.h) {
                let Some(at) = self.arrival(f, p) else {
                    if self.close(f, t, p) {
                        continue;
                    }
                    return None;
                };
                whole[body.of(k[0])] = true;
                if !near.iter().chain(&before).all(|b| self.even(&at, b)) {
                    return None;
                }
                before = Some(at);
                out.push(at);
            }
        }
        let all = (0..corners.len()).all(|k| whole[body.of(k)]);
        out.extend(
            self.edges(&of)
                .into_iter()
                .filter_map(|p| self.arrival(f, p)),
        );
        all.then_some(out)
    }

    /// Points along the sharp edges, where the farthest places are. `of`: the corners of each face.
    fn edges(&self, of: &[[usize; 3]]) -> Vec<V> {
        let mut first: HashMap<[usize; 2], V> = HashMap::new();
        let mut out = Vec::new();
        for (t, k) in self.mesh.tris.iter().zip(of) {
            for (a, b, i, j) in [(t.a, t.b, 0, 1), (t.b, t.c, 1, 2), (t.c, t.a, 2, 0)] {
                let key = [k[i].min(k[j]), k[i].max(k[j])];
                match first.get(&key) {
                    None => {
                        first.insert(key, t.n);
                    }
                    Some(n) if dot(*n, t.n) < SHARP => {
                        let d = sub(b, a);
                        // The corners themselves are looked at already.
                        let n = (len(d) / (SPACING * self.cells.h)).ceil();
                        let inner = (1..n as usize).map(|i| i as f64 / n);
                        out.extend(inner.map(|s| add(a, scale(d, s))));
                    }
                    Some(_) => {}
                }
            }
        }
        out
    }

    /// How the front reaches `p`, a point on the surface.
    fn arrival(&self, f: &Front, p: V) -> Option<Seen> {
        let c = &self.cells;
        let mut near: Vec<(f64, usize)> = c
            .near(p, 2)
            .into_iter()
            .filter(|(i, _)| f.ratio[*i].is_finite())
            .map(|(i, d)| (f.ratio[i] + d / c.wall[i], i))
            .collect();
        // The least sum is nearly always in sight, so the list is not sorted.
        while let Some(k) = (0..near.len()).min_by(|a, b| near[*a].0.total_cmp(&near[*b].0)) {
            let (ratio, cell) = near.swap_remove(k);
            if sees(&self.mesh, c.place[cell], p) {
                return Some(Seen { at: p, ratio, cell });
            }
        }
        None
    }

    /// True when the front reaches the face `t` at most one cell from its point `p`.
    fn close(&self, f: &Front, t: &Tri, p: V) -> bool {
        let middle = scale(add(add(t.a, t.b), t.c), 1.0 / 3.0);
        let d = sub(middle, p);
        let share = (self.cells.h / len(d).max(1e-12)).min(1.0);
        self.arrival(f, add(p, scale(d, share))).is_some()
    }

    /// True when the sums at two points of one face differ by no more than the way between them.
    fn even(&self, a: &Seen, b: &Seen) -> bool {
        let c = &self.cells;
        let step = (a.ratio - b.ratio).abs();
        let wall = c.wall[a.cell].min(c.wall[b.cell]);
        let ends = ENDS * c.h / wall;
        step <= LONGER * len(sub(a.at, b.at)) / wall + ends
            || step <= LONGER * self.ratio(a.at, b.at) + ends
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
}

/// Points on the face `t` in rows along its longest side, about `gap` mm apart.
fn points(t: &Tri, gap: f64) -> Vec<V> {
    let [a, b, c] = [[t.a, t.b, t.c], [t.b, t.c, t.a], [t.c, t.a, t.b]]
        .into_iter()
        .max_by(|x, y| len(sub(x[1], x[0])).total_cmp(&len(sub(y[1], y[0]))))
        .unwrap_or([t.a, t.b, t.c]);
    let long = len(sub(b, a));
    let parts = |l: f64| ((l / gap).ceil() as usize).max(1);
    let share = |i: usize, n: usize| (i as f64 + 0.5) / n as f64;
    let rows = parts(2.0 * t.area / long.max(1e-12));
    let mut out = Vec::new();
    for j in 0..rows {
        let up = share(j, rows);
        let from = add(a, scale(sub(c, a), up));
        let row = scale(sub(b, a), 1.0 - up);
        let n = parts(len(row));
        out.extend((0..n).map(|i| add(from, scale(row, share(i, n)))));
    }
    out
}

/// Numbers in groups that are joined two at a time.
struct Groups(Vec<usize>);

impl Groups {
    fn new(n: usize) -> Groups {
        Groups((0..n).collect())
    }

    fn of(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.of(a), self.of(b));
        self.0[a] = b;
    }
}
