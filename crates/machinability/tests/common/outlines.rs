//! Parts with any outline, built in the tests of the Make it page (CamCraftLabs#1412).
#![allow(dead_code)]

use crate::shapes::{P, Shape, Z, band, closed, down, up};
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
/// gets that round, whatever its angle; its points are 7.5 degrees apart or a little less.
pub fn outline(corners: &[(P, f64)]) -> (Vec<P>, Vec<Side>) {
    let n = corners.len();
    let mut line: Vec<P> = Vec::new();
    let mut sides: Vec<Side> = Vec::new();
    for (i, (p, r)) in corners.iter().enumerate() {
        let (before, after) = (corners[(i + n - 1) % n].0, corners[(i + 1) % n].0);
        let (u, v) = (to(*p, before), to(*p, after));
        let arc: Vec<P> = if *r > 0.0 {
            // Half the angle between the two sides, and how far the round goes round.
            let half = 0.5 * (u[0] * v[0] + u[1] * v[1]).clamp(-1.0, 1.0).acos();
            let round = std::f64::consts::PI - 2.0 * half;
            // The round starts and ends this far from the corner.
            let long = r / half.tan();
            let both = [u[0] + v[0], u[1] + v[1]];
            let reach = r / half.sin() / both[0].hypot(both[1]);
            let middle = [0, 1].map(|k| p[k] + both[k] * reach);
            let steps = (round.to_degrees() / 7.5 - 1e-6).ceil() as usize;
            let at = |i: usize| {
                let turned = round * i as f64 / steps as f64;
                let (from, to) = ((round - turned).sin(), turned.sin());
                [0, 1].map(|k| {
                    let (start, end) = (p[k] + u[k] * long, p[k] + v[k] * long);
                    let out = (start - middle[k]) * from + (end - middle[k]) * to;
                    middle[k] + out / round.sin()
                })
            };
            let arc: Vec<P> = (0..=steps).map(at).collect();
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
/// gets that round. `lie` turns each point.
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

/// A block 80 x 50 x 20 with one pocket `deep` deep, and nothing else cut into it.
pub fn alone(pocket: &[(P, f64)], deep: f64) -> Brep {
    pockets(&[(pocket, deep)])
}

/// A block 80 x 50 x 20 with these pockets, at most four, each with its depth. The top is cut open
/// from a corner of the block to the first point of a pocket: from `[0, 0]` to the first pocket, from
/// `[80, 0]` to the next one, and so on. Nothing may lie on that line.
pub fn pockets(all: &[(&[(P, f64)], f64)]) -> Brep {
    let block = [[0.0, 0.0], [80.0, 0.0], [80.0, 50.0], [0.0, 50.0]];
    let mut s = Shape::default();
    let under = down(&block, 0.0);
    s.plane([0.0, 0.0, -1.0], vec![under]);
    let outer = [
        (vec![[0.0, 0.0], [80.0, 0.0]], [0.0, -1.0, 0.0]),
        (vec![[80.0, 0.0], [80.0, 50.0]], [1.0, 0.0, 0.0]),
        (vec![[80.0, 50.0], [0.0, 50.0]], [0.0, 1.0, 0.0]),
        (vec![[0.0, 50.0], [0.0, 0.0]], [-1.0, 0.0, 0.0]),
    ];
    for (line, n) in outer {
        s.plane(n, band(&line, &line, 0.0, 20.0));
    }
    // The top runs round the block, goes over to each pocket, and round it the other way.
    let mut ring: Vec<P> = Vec::new();
    let mut rounds = Vec::new();
    for (k, corner) in block.iter().enumerate() {
        ring.push(*corner);
        let Some((pocket, deep)) = all.get(k) else {
            continue;
        };
        let (line, sides) = outline(pocket);
        ring.extend(line[..1].iter().chain(line.iter().rev()));
        ring.push(*corner);
        let floor = ears(&line).into_iter().map(|t| up(&t, 20.0 - deep));
        s.plane(Z, floor.collect());
        rounds.push(None);
        for (points, round) in sides {
            let back: Vec<P> = points.iter().rev().copied().collect();
            let quads = band(&back, &back, 20.0 - deep, 20.0);
            if let Some(round) = round {
                s.round(round.r, quads);
            } else {
                let d = to(points[0], points[1]);
                s.plane([-d[1], d[0], 0.0], quads);
            }
            rounds.push(round);
        }
    }
    let top = ears(&ring);
    s.plane(Z, top.into_iter().map(|t| up(&t, 20.0)).collect());
    let mut b = s.done();
    // The underside and the four outer sides come first.
    for (f, round) in b.faces.iter_mut().skip(5).zip(rounds) {
        if let Some(Round { middle, left, .. }) = round {
            f.origin = Some([middle[0], middle[1], 0.0]);
            f.concave = Some(left);
        }
    }
    b
}
