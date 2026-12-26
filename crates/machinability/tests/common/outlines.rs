//! Parts with any outline, built in the tests of the Make it page (CamCraftLabs#1412).
#![allow(dead_code)]

use crate::shapes::{P, Shape, band, closed};
use machinability::brep::Brep;
use machinability::geom::V;

/// A side of an outline: its points, and what a round one is.
pub type Side = (Vec<P>, Option<Round>);

#[derive(Clone, Copy)]
pub struct Round {
    pub middle: P,
    pub r: f64,
    /// The outline turns to the left there.
    pub left: bool,
}

/// Twice the area of the triangle; more than 0 when it turns to the left.
pub fn turn(a: P, b: P, c: P) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The outline in triangles: an ear is cut off as long as there is one.
pub fn ears(line: &[P]) -> Vec<Vec<P>> {
    let (mut left, mut out) = (line.to_vec(), Vec::new());
    while left.len() > 3 {
        let n = left.len();
        let ear = |k: usize| [left[(k + n - 1) % n], left[k], left[(k + 1) % n]];
        let free = |k: &usize| {
            let [a, b, c] = ear(*k);
            let inside =
                |p: P| turn(a, b, p) >= 0.0 && turn(b, c, p) >= 0.0 && turn(c, a, p) >= 0.0;
            let mut others = left.iter().filter(|p| ![a, b, c].contains(*p));
            turn(a, b, c) > 1e-9 && !others.any(|p| inside(*p))
        };
        let k = (0..n).find(free).expect("an ear");
        out.push(ear(k).to_vec());
        left.remove(k);
    }
    out.push(left);
    out
}

/// The direction from `a` to `b`.
pub fn to(a: P, b: P) -> P {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    [d[0] / l, d[1] / l]
}

/// The points and the sides of the outline `corners`, which runs to the left. A corner with a radius
/// gets that round; it must be square.
pub fn outline(corners: &[(P, f64)]) -> (Vec<P>, Vec<Side>) {
    let n = corners.len();
    let mut line: Vec<P> = Vec::new();
    let mut sides: Vec<Side> = Vec::new();
    for (i, (p, r)) in corners.iter().enumerate() {
        let (before, after) = (corners[(i + n - 1) % n].0, corners[(i + 1) % n].0);
        let (u, v) = (to(*p, before), to(*p, after));
        let arc: Vec<P> = if *r > 0.0 {
            let middle = [0, 1].map(|k| p[k] + (u[k] + v[k]) * r);
            let at = |i: usize| {
                let (s, c) = (i as f64 * 7.5).to_radians().sin_cos();
                [0, 1].map(|k| middle[k] - r * (v[k] * c + u[k] * s))
            };
            let arc: Vec<P> = (0..=12).map(at).collect();
            let left = turn(before, *p, after) > 0.0;
            sides.push((
                arc.clone(),
                Some(Round {
                    middle,
                    r: *r,
                    left,
                }),
            ));
            arc
        } else {
            vec![*p]
        };
        line.extend(arc);
        sides.push((Vec::new(), None));
    }
    // The straight sides run from the end of one corner to the start of the next.
    let all = closed(&line);
    let mut k = 0;
    for (points, round) in &mut sides {
        if round.is_some() {
            k += points.len() - 1;
        } else {
            *points = all[k..k + 2].to_vec();
            k += 1;
        }
    }
    (line, sides)
}

/// A part with the outline `corners`, which runs to the left, `h` thick. A corner with a radius
/// gets that round; it must be square. `lie` turns each point.
pub fn prism(corners: &[(P, f64)], h: f64, lie: fn(V) -> V) -> Brep {
    let (line, sides) = outline(corners);
    let mut s = Shape::default();
    let turned = |q: Vec<V>| -> Vec<V> { q.into_iter().map(lie).collect() };
    let flat = ears(&line);
    let level = |z: f64| {
        let up = move |t: &Vec<P>| -> Vec<V> { t.iter().map(|p| [p[0], p[1], z]).collect() };
        flat.iter().map(up).collect::<Vec<_>>()
    };
    let under = level(0.0).into_iter();
    let under = under.map(|t| turned(t.into_iter().rev().collect()));
    s.plane(lie([0.0, 0.0, -1.0]), under.collect());
    let over = level(h).into_iter().map(turned);
    s.plane(lie([0.0, 0.0, 1.0]), over.collect());
    for (points, round) in &sides {
        let quads = band(points, points, 0.0, h).into_iter().map(turned);
        if let Some(round) = round {
            s.round(round.r, quads.collect());
        } else {
            let d = to(points[0], points[1]);
            s.plane(lie([d[1], -d[0], 0.0]), quads.collect());
        }
    }
    let mut b = s.done();
    for (f, (_, round)) in b.faces.iter_mut().skip(2).zip(&sides) {
        if let Some(Round { middle, left, .. }) = round {
            f.origin = Some([middle[0], middle[1], 0.0]);
            f.concave = Some(!left);
        }
    }
    b
}

pub fn sharp(points: &[P]) -> Vec<(P, f64)> {
    points.iter().map(|p| (*p, 0.0)).collect()
}
