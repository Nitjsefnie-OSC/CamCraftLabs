//! The narrowest place on a floor of the Make it page (CamCraftLabs#1412): the sides of the floor that
//! have a wall are measured against each other. Probes on the floor can all miss a short neck between
//! two rooms; its walls cannot be missed. An outward corner is measured in each direction between its
//! two walls, because there neither wall has to face the other side. The two walls of a round inside
//! corner are nearest to each other where the round starts; a tool as thick as the round gets in
//! there, so that is no neck (CamCraftLabs#1420). A line that goes through metal is no neck either.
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
    /// The wall is a round inside corner: its middle, at the level of the floor.
    middle: Option<V>,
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
    let open = |p: V, q: V| open(mesh, d, p, q);
    let mut out = f64::MAX;
    for (i, a) in sides.iter().enumerate() {
        for b in sides.iter().skip(i + 1).filter(|b| a.own || b.own) {
            if let Some(wide) = between(a, b, out, &open) {
                out = out.min(corner(a, b, &sides).map_or(wide, |round| round.max(wide)));
            }
        }
    }
    let points = points(&sides);
    for (i, p) in points.iter().enumerate() {
        for q in points.iter().skip(i + 1).filter(|q| p.own || q.own) {
            let way = sub(q.at, p.at);
            let nearer = len(way) > SAME && len(way) < out;
            let facing = nearer && p.faces(unit(way)) && q.faces(unit(scale(way, -1.0)));
            if facing && open(p.at, q.at) {
                out = len(way);
            }
        }
        for s in sides.iter().filter(|s| p.own || s.own) {
            let to = near(p.at, s);
            let way = sub(to, p.at);
            // Straight on to the wall.
            let square = dot(unit(way), s.into) < SQUARE - 1.0;
            let nearer = len(way) > SAME && len(way) < out;
            if nearer && square && p.faces(unit(way)) && open(p.at, inner(to, s)) {
                out = len(way);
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
            // The back of a side is no wall: the ray started in another body that lies on this one.
            (gap <= FOOT && dot(wall.n, into) > 0.0).then_some(wall.face)
        })?;
        let wall = brep.faces.get(wall)?;
        Some(Side {
            a,
            b,
            into,
            flat: wall.kind == "plane",
            middle: middle(wall, d, a),
            own,
        })
    };
    free.filter_map(side).collect()
}

/// How far apart two sides are whose walls face each other with no metal between them, when that is
/// less than `most`.
fn between(a: &Side, b: &Side, most: f64, open: &impl Fn(V, V) -> bool) -> Option<f64> {
    let facing = if a.flat && b.flat { FLAT } else { ROUND };
    if dot(a.into, b.into) > facing {
        return None;
    }
    // Two pieces that do not cross are nearest to each other at an end of one of them. Where metal
    // stands in that line, the other ends and the middles can still see the other wall.
    let half = |s: &Side| scale(add(s.a, s.b), 0.5);
    let from_a = [a.a, a.b, half(a)].map(|p| (p, near(p, b)));
    let from_b = [b.a, b.b, half(b)].map(|q| (near(q, a), q));
    let mut lines: Vec<(V, V)> = from_a.into_iter().chain(from_b).collect();
    lines.sort_by(|(p, q), (r, s)| len(sub(*q, *p)).total_cmp(&len(sub(*s, *r))));
    let near_enough = lines.into_iter().map(|(p, q)| (p, q, sub(q, p)));
    near_enough
        .take_while(|(_, _, way)| len(*way) < most)
        // The two sides of a rib look away from each other.
        .take_while(|(_, _, way)| dot(*way, a.into) > SAME && dot(*way, b.into) < -SAME)
        .find(|(p, q, _)| open(inner(*p, a), inner(*q, b)))
        .map(|(_, _, way)| len(way))
}

/// No metal stands in the line from `p` to `q`, a little over the floor: the pockets on the two sides
/// of a rib are two places, and the way through the rib is no neck (CamCraftLabs#1420).
fn open(mesh: &Mesh, d: V, p: V, q: V) -> bool {
    let way = unit(sub(q, p));
    let from = add(add(p, scale(way, SAME)), scale(d, OVER));
    let Some((gap, tri)) = mesh.hit(from, way) else {
        return true;
    };
    // A line that comes out of a wall started in metal.
    let out_of = mesh.tris.get(tri).is_some_and(|t| dot(t.n, way) > SQUARE);
    !out_of && gap > len(sub(q, p)) - 3.0 * SAME
}

/// The point `p` of the side `s`, moved a little to its middle: a line from the very end can run
/// along the next wall.
fn inner(p: V, s: &Side) -> V {
    let way = sub(scale(add(s.a, s.b), 0.5), p);
    add(p, scale(unit(way), SAME.min(len(way))))
}

/// The middle of the wall `f` at the level of `at`, when it is a round inside corner along `d`.
fn middle(f: &Face, d: V, at: V) -> Option<V> {
    let round = f.kind == "cylinder" && f.concave == Some(true);
    let (origin, axis) = (f.origin?, f.axis?);
    let along = round && dot(unit(axis), d).abs() > ALIGN;
    along.then(|| add(origin, scale(d, dot(sub(at, origin), d))))
}

/// How thick a tool gets in between `a` and `b` when they are walls of one round inside corner: as
/// thick as the corner is round. Both walls have to run into the round without a bend, and the round
/// has to close the corner between them: it says nothing about an opening, or about the sides of a
/// slot with a flatter round at its end.
fn corner(a: &Side, b: &Side, sides: &[Side]) -> Option<f64> {
    let to_corner = scale(add(a.into, b.into), -1.0);
    // Walls that lie square opposite each other are as far apart as their round is thick.
    if len(to_corner) < SQUARE {
        return None;
    }
    let ahead = unit(to_corner);
    let round = |s: &Side| {
        let middle = s.middle?;
        let r = len(sub(s.a, middle));
        let runs_in = |x: &Side| match x.middle {
            Some(m) => len(sub(m, middle)) < SAME && (len(sub(x.a, m)) - r).abs() < SAME,
            None => {
                let touch = sub(middle, scale(x.into, r));
                let before = |p: V| dot(sub(p, touch), ahead) < SAME;
                let line = dot(sub(x.a, touch), x.into).abs() < SAME;
                x.flat && line && before(x.a) && before(x.b)
            }
        };
        // The farthest point of the corner is on this piece of the round.
        let (p, q) = (sub(s.a, middle), sub(s.b, middle));
        let beside = |v: V| sub(v, scale(ahead, dot(v, ahead)));
        let closes = dot(add(p, q), ahead) > 0.0 && dot(beside(p), beside(q)) < SQUARE * SAME;
        (closes && runs_in(a) && runs_in(b)).then_some(2.0 * r)
    };
    sides.iter().filter_map(round).reduce(f64::min)
}

/// The point of the side `s` nearest to `p`.
fn near(p: V, s: &Side) -> V {
    let long = sub(s.b, s.a);
    let k = dot(sub(p, s.a), long) / dot(long, long).max(1e-12);
    add(s.a, scale(long, k.clamp(0.0, 1.0)))
}
