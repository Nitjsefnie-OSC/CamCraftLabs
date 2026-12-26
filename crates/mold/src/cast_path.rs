//! The way of the feed (CamCraftLabs#1406): from a thick place with no feeder on it to the places
//! where a feeder can stand, the way through the metal whose narrowest place is the widest. When
//! that place is narrower than the thick one, it freezes first and cuts the feed off. The voxels
//! only find the way; its thickness is measured on the mesh, because a wall of one voxel reads
//! as two there, and one of three as four.
//! Provenance: our own geometry (a widest-path search on the voxels of `voxels`); that a casting
//! has to freeze towards its feeder is in Wikipedia, Riser (casting), Theory
//! (https://en.wikipedia.org/wiki/Riser_(casting)).

use crate::cast::Feeder;
use crate::topo::closest_on_triangle;
use crate::voxels::{Grid, Item, offsets};
use machinability::geom::{Mesh, V, add, dot, len, scale, sub};
use std::collections::BinaryHeap;

/// The least reading of the narrowest place, in voxels, for a way that is told: it stands for
/// three voxels across. In a thinner wall the voxels cannot tell one way from another.
const LEAST: f64 = 4.0;
/// The way is said to narrow when its narrowest place is under this share of the thick section,
/// and never to get thinner from `SAME` on (our own choice). Between the two nothing is said.
const NARROW: f64 = 0.8;
const SAME: f64 = 0.95;

/// The best way from a thick place to a feeder.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    /// Where the feeder stands.
    pub feeder: V,
    /// The narrowest place on the way and its thickness in mm; None when the way never gets
    /// thinner than the thick place.
    pub neck: Option<(V, f64)>,
}

/// The voxel at `p`, or the nearest one within two voxels.
fn voxel(g: &Grid, p: V) -> Option<usize> {
    g.at(p).or_else(|| {
        g.nearest(p)
            .filter(|(_, d)| *d <= 2.0 * g.h)
            .map(|(id, _)| id)
    })
}

/// The thickness of the metal at `p`, a point inside: straight across from the nearest surface.
fn across(mesh: &Mesh, p: V) -> Option<f64> {
    let (i, near) = mesh.nearest(p, f64::INFINITY, None, |t, _| {
        len(sub(p, closest_on_triangle(p, t.a, t.b, t.c)))
    })?;
    let t = mesh.tris.get(i)?;
    let inward = if near > 1e-6 {
        scale(sub(p, closest_on_triangle(p, t.a, t.b, t.c)), 1.0 / near)
    } else {
        scale(t.n, -1.0)
    };
    mesh.hit(p, inward).map(|(far, _)| near + far)
}

/// True when the surface lies between `a` and `b`, such as a slit thinner than the voxels.
fn parted(mesh: &Mesh, a: V, b: V) -> bool {
    let d = sub(b, a);
    let l = len(d);
    l > 0.0 && mesh.hit(a, scale(d, 1.0 / l)).is_some_and(|(t, _)| t < l)
}

/// For each voxel, the reading at the narrowest place of the widest way to it from `start`.
fn widest(g: &Grid, start: usize) -> Vec<f64> {
    let offs = offsets();
    let mut best = vec![0.0; g.len()];
    best[start] = g.thickness(start);
    let mut heap = BinaryHeap::from([Item(-best[start], start)]);
    while let Some(Item(wide, id)) = heap.pop() {
        if -wide < best[id] {
            continue;
        }
        for (j, _) in g.neighbours(id, &offs) {
            let next = best[id].min(g.thickness(j));
            if next > best[j] {
                best[j] = next;
                heap.push(Item(-next, j));
            }
        }
    }
    best
}

/// The voxels from `end` back to `start` on the way that reads at least `least` everywhere and
/// keeps to the thickest metal: many ways are as wide as the widest, and one that strays beside
/// it would name a thin place that the feed need not pass.
fn through(g: &Grid, start: usize, end: usize, least: f64) -> Option<Vec<usize>> {
    let offs = offsets();
    let mut cost = vec![(f64::INFINITY, start); g.len()];
    cost[start].0 = 0.0;
    let mut heap = BinaryHeap::from([Item(0.0, start)]);
    while let Some(Item(c, id)) = heap.pop() {
        if id == end {
            break;
        }
        if c > cost[id].0 {
            continue;
        }
        for (j, step) in g.neighbours(id, &offs) {
            let t = g.thickness(j);
            let next = c + step / (t * t);
            if t >= least && next < cost[j].0 {
                cost[j] = (next, id);
                heap.push(Item(next, j));
            }
        }
    }
    let mut out = vec![end];
    let mut id = end;
    while id != start {
        if cost[id].0.is_infinite() {
            return None;
        }
        id = cost[id].1;
        out.push(id);
    }
    Some(out)
}

/// The free top straight above `heart`, when the metal keeps the thick place's `section` all the
/// way up to it, such as the top of a boss: a feeder can stand there, whatever the rest of the part
/// is like (CamCraftLabs#1424). Measured on the mesh at `STEPS` places, so it needs no voxels.
fn own_top(mesh: &Mesh, (heart, section): (V, f64), pull: V) -> Option<V> {
    const STEPS: u32 = 8;
    let (up, i) = mesh.hit(heart, pull)?;
    let top = add(heart, scale(pull, up));
    let looks_up = dot(mesh.tris.get(i)?.n, pull) >= 0.99;
    if !looks_up || mesh.blocked(add(top, scale(pull, 1e-3)), pull) {
        return None;
    }
    let keeps = |k: u32| {
        let p = add(heart, scale(pull, up * f64::from(k) / f64::from(STEPS)));
        across(mesh, p).is_some_and(|thick| thick >= SAME * section)
    };
    (0..STEPS).all(keeps).then_some(top)
}

/// The best way from `heart`, a point in the middle of a thick place of `section` mm, to one of
/// `feeders`. None when no way is found, when the voxels are too coarse to find it, or when it is
/// only a little thinner than the thick place.
fn searched(
    (g, mesh): (&Grid, &Mesh),
    (heart, section): (V, f64),
    feeders: &[Feeder],
    pull: V,
) -> Option<Way> {
    let start = voxel(g, heart)?;
    let best = widest(g, start);
    let (feeder, end) = feeders
        .iter()
        .filter_map(|f| {
            // The middle of the section that the feeder stands on.
            let inside = sub(f.at, scale(pull, f.section / 2.0));
            Some((f.at, voxel(g, inside)?))
        })
        .max_by(|a, b| best[a.1].total_cmp(&best[b.1]))?;
    if best[end] < LEAST * g.h - 1e-9 {
        return None;
    }
    let on_way = through(g, start, end, best[end])?;
    let mut neck = (g.centre(end), across(mesh, g.centre(end))?);
    for pair in on_way.windows(2) {
        let (p, q) = (g.centre(pair[0]), g.centre(pair[1]));
        if parted(mesh, p, q) {
            return None;
        }
        let thick = across(mesh, q)?;
        if thick < neck.1 - 1e-6 {
            neck = (q, thick);
        }
    }
    let neck = if neck.1 < NARROW * section {
        Some(neck)
    } else if neck.1 >= SAME * section {
        None
    } else {
        return None;
    };
    Some(Way { feeder, neck })
}

/// The best way from `heart` to one of `feeders`. When a thin place cuts that one off, but the thick
/// place's own metal goes up to a free top, the way to that top.
pub fn way(on: (&Grid, &Mesh), thick: (V, f64), feeders: &[Feeder], pull: V) -> Option<Way> {
    let found = searched(on, thick, feeders, pull)?;
    if found.neck.is_none() {
        return Some(found);
    }
    let own = own_top(on.1, thick, pull).map(|feeder| Way { feeder, neck: None });
    Some(own.unwrap_or(found))
}
