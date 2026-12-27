//! The way of the melt (MOLD-FLOW, CamCraftLabs#1471) in open boxes with thin walls that lean out by
//! a draft, against the shortest way worked out from the box's own edges, without any cells.
//! Provenance: our own tests; the boxes are those of the review of PR #1472.

use mold::melt::{Melt, Miss, melt};
use mold::mesh::Tri;
use std::time::Instant;

type V = [f64; 3];
const UP: V = [0.0, 0.0, 1.0];
/// The error that docs/mold.md states.
const ERROR: f64 = 0.03;

fn dist(a: V, b: V) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

fn along(a: V, b: V, s: f64) -> V {
    [0, 1, 2].map(|k| a[k] + s * (b[k] - a[k]))
}

/// The least of `f` on 0..1, for an `f` with one valley.
fn least(f: impl Fn(f64) -> f64) -> f64 {
    let (mut a, mut b) = (0.0, 1.0);
    for _ in 0..60 {
        let (c, d) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
        if f(c) < f(d) { b = d } else { a = c }
    }
    f((a + b) / 2.0)
}

/// An open box: `size` is the outside of its bottom and its height, `wall` the thickness of the
/// floor and, square to the wall, of the four walls, which lean out by `draft` degrees.
struct Open {
    /// The corners against the clock: outside at the bottom and the rim, inside at the floor and
    /// the rim.
    foot: [V; 4],
    rim: [V; 4],
    floor: [V; 4],
    lip: [V; 4],
    wall: f64,
}

impl Open {
    fn new(size: V, wall: f64, draft: f64) -> Open {
        let (sin, cos) = draft.to_radians().sin_cos();
        let ring = |z: f64, inside: f64| {
            let out = z * sin / cos - inside * wall / cos;
            let (x, y) = (size[0] / 2.0 + out, size[1] / 2.0 + out);
            [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]]
        };
        Open {
            foot: ring(0.0, 0.0),
            rim: ring(size[2], 0.0),
            floor: ring(wall, 1.0),
            lip: ring(size[2], 1.0),
            wall,
        }
    }

    fn tris(&self) -> Vec<Tri> {
        let mut t = Vec::new();
        let mut quad = |a: V, b: V, c: V, d: V| t.extend([[a, b, c], [a, c, d]]);
        let (f, r, i, l) = (&self.foot, &self.rim, &self.floor, &self.lip);
        quad(f[0], f[3], f[2], f[1]);
        quad(i[0], i[1], i[2], i[3]);
        for k in 0..4 {
            let m = (k + 1) % 4;
            quad(f[k], f[m], r[m], r[k]);
            quad(i[m], i[k], l[k], l[m]);
            quad(r[k], r[m], l[m], l[k]);
        }
        t
    }

    /// The shortest way inside the box from the middle of its bottom to `p`, a point of the rim on
    /// the wall `k`. It bends only on the edges of the hollow: up over the floor's edge into that
    /// wall, or into a wall next to it and round the hollow's corner. The sum of the pieces has one
    /// valley over the places on the edges.
    fn way(&self, p: V, k: usize) -> f64 {
        let gate = [0.0; 3];
        let edge = |w: usize, s: f64| along(self.floor[w], self.floor[(w + 1) % 4], s);
        let own = least(|s| dist(gate, edge(k, s)) + dist(edge(k, s), p));
        // The wall before this one meets it in its corner k, the wall after it in its corner k + 1.
        [((k + 3) % 4, k), ((k + 1) % 4, (k + 1) % 4)]
            .into_iter()
            .map(|(w, corner)| {
                least(|u| {
                    let bend = along(self.floor[corner], self.lip[corner], u);
                    least(|s| dist(gate, edge(w, s)) + dist(edge(w, s), bend)) + dist(bend, p)
                })
            })
            .fold(own, f64::min)
    }

    /// The longest of the shortest ways to the points of the rim, mm.
    fn last(&self) -> f64 {
        let points = (0..4).flat_map(|k| (0..=100).map(move |s| (k, f64::from(s) / 100.0)));
        points
            .map(|(k, s)| self.way(along(self.rim[k], self.rim[(k + 1) % 4], s), k))
            .fold(0.0, f64::max)
    }

    /// The shortest way to `p`, over the walls that it can be on.
    fn way_to(&self, p: V) -> f64 {
        let on = |k: &usize| {
            let (a, b) = (self.rim[*k], self.rim[(k + 1) % 4]);
            let c = if a[0] == b[0] { 0 } else { 1 };
            (p[c] - a[c]).abs() < 2.0 * self.wall
        };
        (0..4)
            .filter(on)
            .map(|k| self.way(p, k))
            .fold(f64::INFINITY, f64::min)
    }
}

/// `p` turned about X by `a`.
fn turned(p: V, a: f64) -> V {
    let (s, c) = a.sin_cos();
    [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]]
}

fn check(what: &str, b: &Open, turn: f64) -> Melt {
    let body: Vec<Tri> = b
        .tris()
        .iter()
        .map(|t| t.map(|p| turned(p, turn)))
        .collect();
    let start = Instant::now();
    let m = melt(&body, [0.0; 3], b.wall, turned(UP, turn)).expect(what);
    let ms = start.elapsed().as_millis();
    let (by_hand, got) = (b.last() / b.wall, m.last[0].ratio);
    let at = turned(m.last[0].at, -turn);
    println!(
        "{what}: {got:.1}, by hand {by_hand:.1}, {:+.1} %, last at {at:.0?}, by hand {:.1} there, cell {:.2}, {ms} ms",
        100.0 * (got / by_hand - 1.0),
        b.way_to(at) / b.wall,
        m.cell_mm,
    );
    m
}

/// The table of the review: no draft gives a detour, and the last place is one of the farthest.
fn every_draft(size: V, wall: f64) {
    let mut wrong = Vec::new();
    for draft in [0.0, 0.5, 1.0, 2.0, 3.0, 5.0] {
        let b = Open::new(size, wall, draft);
        for turn in [0.0, 0.1] {
            let what = format!("{size:?}, wall {wall}, draft {draft}, turned {turn}");
            let m = check(&what, &b, turn);
            let at = b.way_to(turned(m.last[0].at, -turn));
            let off = m.last[0].ratio * wall / b.last() - 1.0;
            if off.abs() > ERROR || at < (1.0 - ERROR) * b.last() {
                wrong.push(what);
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_box_with_a_wall_of_1_2_mm_is_followed_at_every_draft() {
    every_draft([150.0, 100.0, 60.0], 1.2);
}

#[test]
fn a_box_with_a_wall_of_1_5_mm_is_followed_at_every_draft() {
    every_draft([180.0, 120.0, 80.0], 1.5);
}

#[test]
fn a_large_box_with_a_wall_of_1_5_mm_is_followed_at_every_draft() {
    every_draft([200.0, 150.0, 100.0], 1.5);
}

#[test]
fn a_large_box_with_a_wall_of_2_mm_is_followed_at_every_draft() {
    every_draft([200.0, 150.0, 100.0], 2.0);
}

/// Far thinner than a cell: right, or not given.
#[test]
fn a_box_with_a_wall_far_thinner_than_a_cell_is_right_or_refused() {
    for wall in [0.3, 0.5, 0.8] {
        for draft in [0.0, 2.0, 5.0] {
            for turn in [0.0, 0.1] {
                let b = Open::new([200.0, 150.0, 100.0], wall, draft);
                let body: Vec<Tri> = b
                    .tris()
                    .iter()
                    .map(|t| t.map(|p| turned(p, turn)))
                    .collect();
                let what = format!("wall {wall}, draft {draft}, turned {turn}");
                match melt(&body, [0.0; 3], wall, turned(UP, turn)) {
                    Ok(m) => {
                        let off = m.last[0].ratio * wall / b.last() - 1.0;
                        println!("{what}: {:+.1} %, cell {:.2}", 100.0 * off, m.cell_mm);
                        assert!(off.abs() <= ERROR, "{what}: {off}");
                    }
                    Err(miss) => {
                        println!("{what}: {miss:?}");
                        assert_eq!(miss, Miss::Thin);
                    }
                }
            }
        }
    }
}
