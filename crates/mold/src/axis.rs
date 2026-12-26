//! The pull axis of a part, for the repeats of MOLD-WALL-UNIFORM about it (CamCraftLabs#967).
//! Provenance: our own geometry (the normals of a turned face meet its axis); no outside source.

use crate::copies::{COPY_MM, SAME_MM};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// A face turns about an axis when its normals pass the axis within this share of its radius (our
/// own choice: the flats of a meshed face do not pass it exactly).
const TURNED_SHARE: f64 = 0.1;
/// How far (mm) the centre of a ring may be from the middle of the surface and still be the same
/// axis, better placed (our own choice: a ring is matched within `copies::COPY_MM`, so its centre
/// lies within a few of those of the middle; CamCraftLabs#1342).
const STEADY_MM: f64 = 1.0;
/// Two rings with their centres within this many mm turn about the same axis (our own choice: far
/// under the 0.1 mm at which a moved axis gave more rows, and over the rounding of a file).
const AGREE_MM: f64 = 0.01;
/// Two surfaces that differ by less than this share are the same (rounding only).
const SAME_PART: f64 = 1e-6;

/// A point on the axis, the pull, and two directions across it.
#[derive(Debug)]
pub(crate) struct Axis {
    at: V,
    pull: V,
    across: (V, V),
    /// False when the axis is the middle of the surface, without a round face to place it.
    turned: bool,
}

/// Sums over the triangles of one face, weighted by area, seen along the pull: of the lines along
/// the normals (`m`, `b`, `bb`), of the normals, of each normal times its place, and of the area.
#[derive(Default)]
struct Turned {
    m: [f64; 3],
    b: [f64; 2],
    bb: f64,
    n: [f64; 2],
    np: f64,
    w: f64,
}

impl Turned {
    /// Adds a triangle of area `w` at `p` with the normal `n`. The normal passes the point c when
    /// a . c = a . p, with a across the normal.
    fn add(&mut self, w: f64, p: [f64; 2], n: [f64; 2]) {
        let a = [-n[1], n[0]];
        let ap = a[0] * p[0] + a[1] * p[1];
        self.m[0] += w * a[0] * a[0];
        self.m[1] += w * a[0] * a[1];
        self.m[2] += w * a[1] * a[1];
        self.b[0] += w * a[0] * ap;
        self.b[1] += w * a[1] * ap;
        self.bb += w * ap * ap;
        self.n[0] += w * n[0];
        self.n[1] += w * n[1];
        self.np += w * (n[0] * p[0] + n[1] * p[1]);
        self.w += w;
    }

    /// The point where the normals meet (least squares) and the radius there, if they do meet.
    fn centre(&self) -> Option<([f64; 2], f64)> {
        let ([xx, xy, yy], [bx, by]) = (self.m, self.b);
        let det = xx * yy - xy * xy;
        // Normals all one way, as on a flat face, meet nowhere.
        if det <= 1e-3 * self.w * self.w {
            return None;
        }
        let c = [(yy * bx - xy * by) / det, (xx * by - xy * bx) / det];
        let off = (self.bb - c[0] * bx - c[1] * by).max(0.0) / self.w;
        let radius = (self.np - c[0] * self.n[0] - c[1] * self.n[1]).abs() / self.w;
        (off.sqrt() <= TURNED_SHARE * radius).then_some((c, radius))
    }
}

/// The ring of faces that a face repeats in about the pull, as a place for the axis.
struct Ring {
    /// The point about which the middles of the faces turn into one another.
    centre: V,
    /// How far (mm) the centre is from the axis the ring was found about.
    off: f64,
    /// The most (mm) a middle is from its even turn about the centre.
    worst: f64,
}

impl Ring {
    /// True when this ring places the axis better than `other`, each with the surface that turns
    /// about its centre: more surface is better, so a small post beside the axis does not count for
    /// more than the arms, however many sides it has, and one ring that is a little off does not
    /// count for more than the others together. Of two with the same surface, the one that turns
    /// better, and then the one nearer to the axis it was found about: the order of the faces in
    /// the file does not choose.
    fn before(&self, surface: f64, (other, most): (&Ring, f64)) -> bool {
        if (surface - most).abs() > SAME_PART * most {
            return surface > most;
        }
        if (self.worst - other.worst).abs() > SAME_MM {
            return self.worst < other.worst;
        }
        self.off < other.off - SAME_MM
    }
}

impl Axis {
    /// The axis comes from the part, so it moves and turns with it: the axis of the largest face
    /// that turns about the pull and goes round the middle of the surface, or else that middle.
    /// The middle of the part's box is off the axis when a handle sticks out, and it goes
    /// elsewhere when the part turns.
    pub(crate) fn of(mesh: &Mesh, pull: V) -> Axis {
        let e0 = if dot(pull, [1.0, 0.0, 0.0]).abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let e1 = unit(sub(e0, scale(pull, dot(e0, pull))));
        let e2 = cross(pull, e1);
        let (mut sum, mut area) = ([0.0; 3], 0.0);
        for t in &mesh.tris {
            sum = add(sum, scale(add(add(t.a, t.b), t.c), t.area / 3.0));
            area += t.area;
        }
        let middle = scale(sum, 1.0 / f64::max(area, f64::MIN_POSITIVE));
        let mut faces: BTreeMap<usize, Turned> = BTreeMap::new();
        for t in &mesh.tris {
            let (x, y) = (dot(t.n, e1), dot(t.n, e2));
            let l = x.hypot(y);
            if l > 0.1 {
                let v = sub(scale(add(add(t.a, t.b), t.c), 1.0 / 3.0), middle);
                let face = faces.entry(t.face).or_default();
                face.add(t.area, [dot(v, e1), dot(v, e2)], [x / l, y / l]);
            }
        }
        let (mut at, mut most) = ([0.0; 2], 0.0);
        for f in faces.values() {
            if let Some((c, radius)) = f.centre()
                && c[0].hypot(c[1]) < radius
                && f.w > most * (1.0 + 1e-9)
            {
                (at, most) = (c, f.w);
            }
        }
        Axis {
            at: add(middle, add(scale(e1, at[0]), scale(e2, at[1]))),
            pull,
            across: (e1, e2),
            turned: most > 0.0,
        }
    }

    /// The axis every row of the wall rule serves (CamCraftLabs#1342). The middle of the surface
    /// moves when one arm is low, and the step of another arm then stands on the ramp of this one
    /// turned about it, so `copies::place` reads the copies as differing. The middles of the faces
    /// that repeat about the axis put it where the repeats are: the centre of a ring of them, when
    /// the ring turns about it within `copies::COPY_MM` and the centre lies within `STEADY_MM` of
    /// the middle. Of such centres, the one that the most surface turns about is the axis
    /// (`Ring::before`). A round face already places the axis, so this leaves it alone.
    pub(crate) fn steady(self, brep: &Brep, mesh: &Mesh) -> Axis {
        if self.turned {
            return self;
        }
        let middles = crate::copies::middles(brep, mesh);
        let copies = crate::copies::copies(brep, mesh, &self);
        // The ring of each face that has one, with the surface of that face.
        let fits = |r: &Ring| r.worst <= COPY_MM && r.off <= STEADY_MM;
        let rings = copies.iter().zip(&middles).filter_map(|(faces, m)| {
            let ring = self.ring(&middles, faces.as_ref()?)?;
            fits(&ring).then_some((ring, m.1))
        });
        let rings: Vec<(Ring, f64)> = rings.collect();
        let mut best: Option<(&Ring, f64)> = None;
        for (ring, _) in &rings {
            let with = rings
                .iter()
                .filter(|(r, _)| len(sub(r.centre, ring.centre)) <= AGREE_MM);
            let surface = with.map(|(_, area)| area).sum();
            if best.is_none_or(|b| ring.before(surface, b)) {
                best = Some((ring, surface));
            }
        }
        match best {
            Some((ring, _)) => Axis {
                at: ring.centre,
                ..self
            },
            None => self,
        }
    }

    /// The centre c and the first middle p about it for which the middles m_k of `faces`, seen
    /// across the pull, are best (least squares) c + R^k p, with R the even turn of the ring. The
    /// even turns of p add up to nothing, so c is the mean of the middles and p the mean of the
    /// middles turned back: every face counts the same, and it does not matter which comes first.
    fn ring(&self, middles: &[(V, f64)], faces: &[usize]) -> Option<Ring> {
        let n = faces.len();
        if n < 3 {
            return None;
        }
        let (e1, e2) = self.across;
        let seen = |f: usize| {
            let v = sub(middles[f].0, self.at);
            [dot(v, e1), dot(v, e2)]
        };
        let at: Vec<[f64; 2]> = faces.iter().map(|&f| seen(f)).collect();
        let mean = |i: usize| at.iter().map(|m| m[i]).sum::<f64>() / n as f64;
        let c = [mean(0), mean(1)];
        let back = |(k, m): (usize, &[f64; 2])| {
            let (sin, cos) = (TAU * k as f64 / n as f64).sin_cos();
            let (x, y) = (m[0] - c[0], m[1] - c[1]);
            [x * cos + y * sin, y * cos - x * sin]
        };
        let back: Vec<[f64; 2]> = at.iter().enumerate().map(back).collect();
        let first = |i: usize| back.iter().map(|m| m[i]).sum::<f64>() / n as f64;
        let p = [first(0), first(1)];
        let miss = back.iter().map(|m| (m[0] - p[0]).hypot(m[1] - p[1]));
        Some(Ring {
            centre: add(self.at, add(scale(e1, c[0]), scale(e2, c[1]))),
            off: c[0].hypot(c[1]),
            worst: miss.fold(0.0, f64::max),
        })
    }

    /// A place about the axis: (distance from the axis, height along it, angle around it).
    pub(crate) fn polar(&self, p: V) -> (f64, f64, f64) {
        let v = sub(p, self.at);
        let h = dot(v, self.pull);
        let w = sub(v, scale(self.pull, h));
        let (e1, e2) = self.across;
        (len(w), h, f64::atan2(dot(w, e2), dot(w, e1)))
    }

    /// The direction `v` turned about the axis by `angle`.
    pub(crate) fn along(&self, v: V, angle: f64) -> V {
        let (sin, cos) = angle.sin_cos();
        let up = scale(self.pull, dot(v, self.pull));
        let across = sub(v, up);
        let side = cross(self.pull, across);
        add(up, add(scale(across, cos), scale(side, sin)))
    }

    /// The point `p` turned about the axis by `angle`.
    pub(crate) fn turned(&self, p: V, angle: f64) -> V {
        add(self.at, self.along(sub(p, self.at), angle))
    }
}

#[cfg(test)]
#[path = "axis_tests.rs"]
mod tests;
