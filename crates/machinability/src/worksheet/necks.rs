//! The narrowest place on a floor of the Make it page (CamCraftLabs#1412): the sides of the floor that
//! have a wall are measured against each other. Probes on the floor can all miss a short neck between
//! two rooms; its walls cannot be missed. An outward corner is measured in each direction between its
//! two walls, because there neither wall has to face the other side.
//! Provenance: our own geometry on the triangles of the floor, with rays for its walls.

use super::route::ALIGN;
use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, dot, len, scale, sub, unit};
use std::collections::BTreeMap;

/// Lengths within this are the same, mm.
const SAME: f64 = 0.01;
/// A wall is looked for this far over the floor, mm.
const OVER: f64 = 0.05;
/// A wall can start this far from the side of the floor, mm: there may be a round at its foot.
const FOOT: f64 = 1.0;
/// Flat walls close a place when they are within 60 degrees of facing each other.
const FLAT: f64 = -0.5;
/// Others within 15 degrees: two pieces of one round inside corner do not face each other.
const ROUND: f64 = -0.966;
/// Directions are square within this.
const SQUARE: f64 = 1e-3;

/// A straight piece of the side of a floor, with a wall on it.
struct Side {
    a: V,
    b: V,
    /// Square to the piece, from the wall to the floor.
    into: V,
    flat: bool,
    /// It is a side of the floor itself, and not of its neighbour at the same level.
    own: bool,
}

/// A point where walls of the floor meet.
struct Point {
    at: V,
    own: bool,
    /// For each of its walls: the way along it, away from the point, and the way to the floor.
    walls: Vec<(V, V)>,
}

impl Point {
    /// No wall comes out in front of another one: it is not an inside corner.
    fn stands_out(&self) -> bool {
        let ahead = |along: &V| {
            self.walls
                .iter()
                .any(|(_, into)| dot(*along, *into) > SQUARE)
        };
        !self.walls.iter().any(|(along, _)| ahead(along))
    }

    /// The point is the nearest one of its walls for something that lies along `way`.
    fn faces(&self, way: V) -> bool {
        self.walls
            .iter()
            .all(|(along, _)| dot(*along, way) <= SQUARE)
            && self.walls.iter().any(|(_, into)| dot(*into, way) > SQUARE)
    }
}

/// The narrowest place between two walls round `floor`, which looks along `d`, mm; `f64::MAX` when
/// no two walls face each other. A floor can be cut in two faces: those at its level count too.
pub fn least(brep: &Brep, mesh: &Mesh, floor: usize, d: V) -> f64 {
    let level = |f: &Face| f.vertices.first().map_or(f64::MAX, |v| dot(*v, d));
    let Some(high) = brep.faces.get(floor).map(level) else {
        return f64::MAX;
    };
    let same =
        |f: &&Face| f.kind == "plane" && dot(f.normal, d) > ALIGN && (level(f) - high).abs() < SAME;
    let faces = brep.faces.iter().filter(same);
    let sides = faces.flat_map(|f| sides(brep, mesh, f, d, f.id == floor));
    let sides: Vec<Side> = sides.collect();
    let mut out = f64::MAX;
    for (i, a) in sides.iter().enumerate() {
        for b in sides.iter().skip(i + 1).filter(|b| a.own || b.own) {
            out = between(a, b).map_or(out, |wide| wide.min(out));
        }
    }
    let points = points(&sides);
    for (i, p) in points.iter().enumerate() {
        for q in points.iter().skip(i + 1).filter(|q| p.own || q.own) {
            let way = sub(q.at, p.at);
            if len(way) > SAME && p.faces(unit(way)) && q.faces(unit(scale(way, -1.0))) {
                out = out.min(len(way));
            }
        }
        for s in sides.iter().filter(|s| p.own || s.own) {
            let way = sub(near(p.at, s), p.at);
            // Straight on to the wall.
            let square = dot(unit(way), s.into) < SQUARE - 1.0;
            if len(way) > SAME && square && p.faces(unit(way)) {
                out = out.min(len(way));
            }
        }
    }
    out
}

fn key(v: V) -> [i64; 3] {
    v.map(|x| (x * 1e5).round() as i64)
}

/// The ends of the sides, without the inside corners.
fn points(sides: &[Side]) -> Vec<Point> {
    let mut all: BTreeMap<[i64; 3], Point> = BTreeMap::new();
    for s in sides.iter().filter(|s| key(s.a) != key(s.b)) {
        for (at, end) in [(s.a, s.b), (s.b, s.a)] {
            let point = all.entry(key(at)).or_insert(Point {
                at,
                own: false,
                walls: Vec::new(),
            });
            point.own |= s.own;
            point.walls.push((unit(sub(end, at)), s.into));
        }
    }
    all.into_values().filter(Point::stands_out).collect()
}

/// The sides of `f` that have a wall: the sides of its triangles that only one triangle has.
fn sides(brep: &Brep, mesh: &Mesh, f: &Face, d: V, own: bool) -> Vec<Side> {
    // How many triangles have the side, its ends, and the third corner of the last one.
    let mut all: BTreeMap<[[i64; 3]; 2], (usize, [V; 3])> = BTreeMap::new();
    for t in &f.triangles {
        let [Some(a), Some(b), Some(c)] = t.map(|i| f.vertices.get(i).copied()) else {
            continue;
        };
        for [a, b, c] in [[a, b, c], [b, c, a], [c, a, b]] {
            let (k, l) = (key(a), key(b));
            let side = all.entry([k.min(l), k.max(l)]);
            side.or_insert((0, [a, b, c])).0 += 1;
        }
    }
    let free = all.into_values().filter(|(count, _)| *count == 1);
    let side = |(_, [a, b, c]): (usize, [V; 3])| {
        let along = unit(sub(b, a));
        let up = sub(c, a);
        let into = unit(sub(up, scale(along, dot(up, along))));
        let wall = [0.5, 0.1, 0.9].into_iter().find_map(|k| {
            let foot = add(a, scale(sub(b, a), k));
            let from = add(foot, add(scale(into, SAME), scale(d, OVER)));
            let (gap, tri) = mesh.hit(from, scale(into, -1.0))?;
            let wall = mesh.tris.get(tri)?;
            (gap <= FOOT).then_some(wall.face)
        })?;
        let flat = brep.faces.get(wall).is_some_and(|w| w.kind == "plane");
        Some(Side {
            a,
            b,
            into,
            flat,
            own,
        })
    };
    free.filter_map(side).collect()
}

/// How far apart two sides are whose walls face each other with the floor between them.
fn between(a: &Side, b: &Side) -> Option<f64> {
    let facing = if a.flat && b.flat { FLAT } else { ROUND };
    if dot(a.into, b.into) > facing {
        return None;
    }
    // Two pieces that do not cross are nearest to each other at an end of one of them.
    let ways = [
        sub(near(a.a, b), a.a),
        sub(near(a.b, b), a.b),
        sub(b.a, near(b.a, a)),
        sub(b.b, near(b.b, a)),
    ];
    let way = ways
        .into_iter()
        .min_by(|x, y| len(*x).total_cmp(&len(*y)))?;
    // The two sides of a rib look away from each other.
    (dot(way, a.into) > SAME && dot(way, b.into) < -SAME).then(|| len(way))
}

/// The point of the side `s` nearest to `p`.
fn near(p: V, s: &Side) -> V {
    let long = sub(s.b, s.a);
    let k = dot(sub(p, s.a), long) / dot(long, long).max(1e-12);
    add(s.a, scale(long, k.clamp(0.0, 1.0)))
}
