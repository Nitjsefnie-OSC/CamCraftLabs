//! What holds a rigid body that is pulled off another one (CamCraftLabs#961): the places where the
//! body that stays reaches over the body that moves, and how far.
//! Provenance: our own geometry and ray casting.
//!
//! The body that moves along the pull runs into a point of the other one exactly when it lies
//! under that point, seen along the pull. The depth of a hook is how far such a point must go
//! sideways until nothing of the moving body is under it any more.

use crate::finished::TOUCH_MM;
use machinability::geom::{Mesh, Sample, Tri, V, add, cross, dot, len, scale, sub, unit};
use serde::Serialize;
use std::collections::BTreeSet;
use std::f64::consts::TAU;

/// The ways to the side that are tried.
const SIDES: usize = 32;
/// A point is lifted this far off the surface it may lie on, mm.
const LIFT_MM: f64 = 1e-3;
/// The way to the side grows by this share of itself, and by no less than half of [`TOUCH_MM`].
const GROW: f64 = 0.1;
/// Halvings between the last covered place and the first free one.
const HALVINGS: usize = 12;
/// The points on the sides of a triangle are about this far apart, mm, and no more than so many.
const RIM_MM: f64 = 2.0;
const RIM_MOST: f64 = 16.0;
/// One of these points is kept in each cube of this side, mm, or of this share of the body's length:
/// a fine mesh has far more sides than the answer needs.
const CUBE_MM: f64 = 0.5;
const CUBE_SHARE: f64 = 0.005;
/// The most surfaces that a way to the side leaves before it gives up.
const LEAVES: usize = 8;

/// Where one body reaches over another.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hook {
    /// How far the farthest place must go sideways to come free, mm.
    pub depth_mm: f64,
    /// That place, on the body that stays.
    pub at: V,
    /// The faces of the moving body under the hook; the one under `at` comes first.
    pub faces: Vec<usize>,
    /// The surface of the staying body that is held, mm2.
    pub area_mm2: f64,
}

/// True when the moving body lies under `p`.
fn covered(moving: &Mesh, p: V, down: V) -> bool {
    moving.hit(p, down).is_some()
}

/// How far a point can go from `p` along `side` before it runs into the moving body. A surface that
/// it leaves from inside does not stop it: two meshes of one round surface cross each other.
fn room(moving: &Mesh, p: V, side: V) -> f64 {
    let (mut from, mut gone) = (p, 0.0);
    for _ in 0..LEAVES {
        let Some((t, i)) = moving.hit(from, side) else {
            return f64::INFINITY;
        };
        if moving.tris.get(i).is_none_or(|t| dot(t.n, side) < 0.0) {
            return gone + t;
        }
        gone += t + LIFT_MM;
        from = add(p, scale(side, gone));
    }
    gone
}

/// The least way to a side where nothing of the moving body is under the point, not longer than
/// `most`.
fn way(moving: &Mesh, p: V, down: V, side: V, most: f64) -> Option<f64> {
    let free = |r: f64| !covered(moving, add(p, scale(side, r)), down);
    let (mut held, mut r) = (0.0, TOUCH_MM);
    loop {
        // The last step ends at `most`, so that no free place before it is missed.
        r = r.min(most);
        if free(r) {
            for _ in 0..HALVINGS {
                let middle = (held + r) / 2.0;
                if free(middle) {
                    r = middle
                } else {
                    held = middle
                }
            }
            return Some(r);
        }
        if r >= most {
            return None;
        }
        held = r;
        r += (GROW * r).max(TOUCH_MM / 2.0);
    }
}

/// True when a point is free, within the mesh of the reader: most points of a drafted wall are.
fn loose(moving: &Mesh, p: V, down: V, sides: &[V]) -> bool {
    let near = |s: V| !covered(moving, add(p, scale(s, TOUCH_MM)), down);
    let mut sides = sides.iter();
    sides.any(|s| near(*s) && room(moving, p, *s) >= TOUCH_MM)
}

/// The way of `p` to the nearest free place, over all sides. The search ends at a way of `enough`
/// or less.
fn depth(moving: &Mesh, p: V, down: V, sides: &[V], enough: f64) -> f64 {
    // Past the moving body every place is free.
    let past = 2.0 * len(sub(moving.hi, moving.lo)) + len(sub(p, moving.lo));
    let least = |open: bool| {
        let mut best = f64::INFINITY;
        for s in sides {
            let room = if open { room(moving, p, *s) } else { past };
            let most = best.min(room).min(past);
            best = way(moving, p, down, *s, most).map_or(best, |r| r.min(best));
            if best <= enough {
                break;
            }
        }
        best
    };
    let open = least(true);
    // A ledge that rises toward its edge closes every side: then the way over the edge counts.
    if open.is_finite() { open } else { least(false) }
}

/// Points on the sides of a triangle, a little inside it, with no surface of their own: the farthest
/// place of a flat hook is on a side.
fn rim(t: &Tri) -> impl Iterator<Item = Sample> {
    let middle = scale(add(t.a, add(t.b, t.c)), 1.0 / 3.0);
    let sides = [(t.a, t.b), (t.b, t.c), (t.c, t.a)].into_iter();
    let along = sides.flat_map(|(a, b)| {
        let side = sub(b, a);
        let n = (len(side) / RIM_MM).ceil().clamp(1.0, RIM_MOST) as usize;
        (0..n).map(move |k| add(a, scale(side, k as f64 / n as f64)))
    });
    along.map(move |p| {
        let way = sub(middle, p);
        Sample {
            p: add(p, scale(way, LIFT_MM / len(way).max(LIFT_MM))),
            n: t.n,
            face: t.face,
            w: 0.0,
        }
    })
}

/// The [`rim`] points of the triangles that look against `pull`, one in each cube.
fn rims(still: &Mesh, pull: V) -> Vec<Sample> {
    let cube = (CUBE_SHARE * len(sub(still.hi, still.lo))).max(CUBE_MM);
    let mut seen: BTreeSet<[i64; 3]> = BTreeSet::new();
    let own = still.tris.iter().filter(|t| dot(t.n, pull) < 0.0);
    own.flat_map(rim)
        .filter(|s| seen.insert(s.p.map(|x| (x / cube).floor() as i64)))
        .collect()
}

/// The face of the moving body right under `p`.
fn face_under(moving: &Mesh, p: V, pull: V) -> Option<usize> {
    let (_, i) = moving.hit(add(p, scale(pull, TOUCH_MM)), scale(pull, -1.0))?;
    moving.tris.get(i).map(|t| t.face)
}

/// The ways to the side, square to `pull`.
fn sides(pull: V) -> Vec<V> {
    let axis = if pull[0].abs() < 0.6 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(pull, axis));
    let v = cross(pull, u);
    (0..SIDES)
        .map(|k| TAU * k as f64 / SIDES as f64)
        .map(|a| add(scale(u, a.cos()), scale(v, a.sin())))
        .collect()
}

/// The point over `s` when the moving body, on its way along `pull`, is held there.
fn held(moving: &Mesh, s: &Sample, pull: V, sides: &[V]) -> Option<V> {
    let (p, down) = (add(s.p, scale(pull, LIFT_MM)), scale(pull, -1.0));
    let under = dot(s.n, pull) < -1e-6 && covered(moving, p, down);
    (under && !loose(moving, p, down, sides)).then_some(p)
}

/// The surface of the staying body, of the points on it, that holds the body `moving`, mm2.
pub fn held_area(moving: &Mesh, still: &[Sample], pull: V) -> f64 {
    let sides = sides(pull);
    let all = still.iter();
    let all = all.filter(|s| held(moving, s, pull, &sides).is_some());
    all.map(|s| s.w).sum()
}

/// What of the body `still`, with the points on it, holds the body `moving` along `pull`. A hook of
/// [`TOUCH_MM`] or less is not told from the meshes and gives None.
pub fn hook(moving: &Mesh, still: (&Mesh, &[Sample]), pull: V) -> Option<Hook> {
    let (sides, down) = (sides(pull), scale(pull, -1.0));
    let mut area = 0.0;
    let mut deepest: Option<(f64, V, Option<usize>)> = None;
    let mut faces: BTreeSet<usize> = BTreeSet::new();
    let points = still.1.iter().copied();
    for s in points.chain(rims(still.0, pull)) {
        let Some(p) = held(moving, &s, pull, &sides) else {
            continue;
        };
        area += s.w;
        let face = face_under(moving, p, pull);
        faces.extend(face);
        let most = deepest.map_or(0.0, |(d, ..)| d);
        let d = depth(moving, p, down, &sides, most);
        if d > most {
            deepest = Some((d, s.p, face));
        }
    }
    let (depth_mm, at, first) = deepest.filter(|(d, ..)| *d > TOUCH_MM)?;
    let rest = faces.into_iter().filter(|f| Some(*f) != first);
    Some(Hook {
        depth_mm,
        at,
        faces: first.into_iter().chain(rest).collect(),
        area_mm2: area,
    })
}
