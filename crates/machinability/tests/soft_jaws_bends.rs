//! One tip against two in the soft jaws (CamCraftLabs#1440) holds only a solid body. A sheet, a rim
//! or spokes between the three places would bend, so they are refused, however thick the sheet is.
//! Each part is an upright prism, given as convex pieces that share their corners.

#[path = "common/shapes.rs"]
mod shapes;

use machinability::Settings;
use machinability::brep::Brep;
use machinability::geom::unit;
use machinability::jaws::{self, JawType, Jaws, Refusal, Sizes};
use machinability::plan::{Hold, Setup};
use shapes::{P, Shape, Z, band, down, up};
use std::collections::BTreeSet;
use std::f64::consts::PI;

/// A prism from `z` = 0 to `high`. An edge that two pieces share is inside; the others are walls.
fn prism(pieces: &[Vec<P>], high: f64) -> Brep {
    let key = |p: P| p.map(|c| (c * 1e6).round() as i64);
    let edges = |p: &Vec<P>| -> Vec<[P; 2]> {
        let next = p.iter().cycle().skip(1);
        p.iter().zip(next).map(|(a, b)| [*a, *b]).collect()
    };
    let all: Vec<[P; 2]> = pieces.iter().flat_map(edges).collect();
    let there: BTreeSet<_> = all.iter().map(|e| e.map(key)).collect();
    let mut s = Shape::default();
    s.plane(
        [0.0, 0.0, -1.0],
        pieces.iter().map(|p| down(p, 0.0)).collect(),
    );
    s.plane(Z, pieces.iter().map(|p| up(p, high)).collect());
    for [a, b] in all {
        if !there.contains(&[key(b), key(a)]) {
            let out = unit([b[1] - a[1], a[0] - b[0], 0.0]);
            s.plane(out, band(&[a, b], &[a, b], 0.0, high));
        }
    }
    s.done()
}

/// A sheet `t` thick over a line of points from left to right.
fn sheet(line: &[P], t: f64) -> Vec<Vec<P>> {
    let over = |p: P| [p[0], p[1] + t];
    let piece = |w: &[P]| vec![w[0], w[1], over(w[1]), over(w[0])];
    line.windows(2).map(piece).collect()
}

/// A hat section `high` high over all: the crown and each flange `flat` wide, each web `web` wide.
fn hat(flat: f64, web: f64, high: f64, t: f64) -> Vec<Vec<P>> {
    let (c, y) = (flat / 2.0, high - t);
    let (w, e) = (c + web, c + web + flat);
    let line = [[-e, 0.0], [-w, 0.0], [-c, y], [c, y], [w, 0.0], [e, 0.0]];
    sheet(&line, t)
}

/// The boxes of a grid that the rows of `map` mark with `#`, the first row at the top.
fn grid(xs: &[f64], ys: &[f64], map: &[&str]) -> Vec<Vec<P>> {
    let mut out = Vec::new();
    for (row, y) in map.iter().rev().zip(ys.windows(2)) {
        for (c, x) in row.chars().zip(xs.windows(2)) {
            if c == '#' {
                out.push(vec![[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]]);
            }
        }
    }
    out
}

/// A gear of the module `m`: the radius of its bore, and for a wheel with spokes the radius of the
/// inside of its rim and how many sectors there are from spoke to spoke (two for each tooth).
fn gear(teeth: usize, m: f64, bore: f64, spokes: Option<(f64, usize)>) -> Vec<Vec<P>> {
    let r = m * teeth as f64 / 2.0;
    let point = |radius: f64, angle: f64| -> P { [radius * angle.cos(), radius * angle.sin()] };
    let step = 2.0 * PI / teeth as f64;
    let ends = |half: f64, k: usize| [-half, half].map(|h| k as f64 * step + h * m / r);
    let foot = r - 1.25 * m;
    let mut out = Vec::new();
    for k in 0..teeth {
        let ([a, b], [c, d], next) = (ends(1.1, k), ends(0.35, k), ends(1.1, k + 1)[0]);
        out.push(vec![
            point(foot, a),
            point(r + m, c),
            point(r + m, d),
            point(foot, b),
        ]);
        for (i, [from, to]) in [[a, b], [b, next]].into_iter().enumerate() {
            let mut ring = |inner: f64, outer: f64| {
                let mut p = vec![point(outer, from), point(outer, to)];
                p.push(point(inner, to));
                if inner > 0.0 {
                    p.push(point(inner, from));
                }
                out.push(p);
            };
            match spokes {
                None => ring(bore, foot),
                Some((rim, every)) => {
                    let hub = bore * 1.5;
                    ring(bore, hub);
                    ring(rim, foot);
                    if (2 * k + i) % every == 0 {
                        ring(hub, rim);
                    }
                }
            }
        }
    }
    out
}

fn place(pieces: &[Vec<P>], high: f64) -> Result<Jaws, Refusal> {
    let setup = Setup {
        side: "here".into(),
        direction: Z,
        faces: vec![],
        hold: Hold::None,
    };
    let sizes = Sizes::load().expect("the 4 in jaw sizes");
    let s = Settings::default();
    let b = prism(pieces, high);
    jaws::place(&b, (&setup, &[]), JawType::Soft, &s, &sizes)
}

fn bends(what: &str, pieces: &[Vec<P>]) {
    match place(pieces, 20.0) {
        Err(Refusal::Bends) => {}
        other => panic!("{what}: {other:?}"),
    }
}

/// The hat of the review, in thinner and thicker sheet, and hats so deep and narrow that the way
/// from the crown to the flanges is steep.
#[test]
fn a_hat_section_is_refused() {
    for t in [0.5, 1.0, 1.5, 2.0, 3.0, 5.0] {
        bends(&format!("hat, sheet {t}"), &hat(20.0, 6.0, 15.0, t));
        bends(&format!("deep hat, sheet {t}"), &hat(12.0, 8.0, 50.0, t));
        bends(&format!("steep hat, sheet {t}"), &hat(12.0, 2.0, 35.0, t));
    }
}

/// A strap 2 mm thick with a pad in the middle of one side and at both ends of the other.
#[test]
fn a_strap_with_pads_is_refused() {
    let xs = [-20.0, -17.0, -1.5, 1.5, 17.0, 20.0];
    for (pad, t) in [(0.5, 2.0), (0.05, 2.0), (0.5, 10.0)] {
        let ys = [0.0, pad, pad + t, 2.0 * pad + t];
        let map = ["..#..", "#####", "#...#"];
        bends(&format!("strap {t}, pads {pad}"), &grid(&xs, &ys, &map));
    }
}

/// A channel with a pad on its base as wide as the ends of its legs.
#[test]
fn a_channel_is_refused() {
    for t in [1.5, 3.0, 6.0] {
        for (deep, out) in [(15.0, 18.0), (25.0, 30.0)] {
            let half = t / 2.0;
            let xs = [-out, t - out, -half, half, out - t, out];
            let ys = [0.0, deep, deep + t, deep + t + 0.5];
            let map = ["..#..", "#####", "#...#"];
            bends(&format!("channel {t}, {deep} deep"), &grid(&xs, &ys, &map));
        }
    }
}

/// A corrugated sheet: one crest and two troughs.
#[test]
fn a_wave_is_refused() {
    for (long, high) in [(20.0, 10.0), (20.0, 20.0)] {
        for t in [1.0, 2.0, 4.0] {
            let y = |x: f64| high * (1.0 + (PI * x / long).cos()) / 2.0;
            // The half steps put a flat 1 mm wide on the crest and on each trough.
            let steps = (-26..26).map(|i| f64::from(i) + 0.5);
            let line: Vec<P> = steps.map(|x| [x, y(x)]).collect();
            bends(&format!("wave {high} high, sheet {t}"), &sheet(&line, t));
        }
    }
}

/// An ordinary bore leaves a gear a solid body. A big one leaves a rim, which bends, and so do
/// spokes.
#[test]
fn a_gear_bends_when_only_a_rim_is_left() {
    for m in [2.0, 3.0, 4.0] {
        for teeth in [9, 13, 17, 23] {
            let root = m * (teeth as f64 / 2.0 - 1.25);
            for share in [0.0, 0.1, 0.2, 0.3] {
                let what = format!("{teeth} teeth of module {m}, bore {share} of the root");
                let j = place(&gear(teeth, m, share * root, None), 15.0);
                let j = j.unwrap_or_else(|e| panic!("{what}: {e:?}"));
                assert!((j.grip_height - 15.0).abs() < 1e-6, "{what}: {j:?}");
            }
            for share in [0.4, 0.6, 0.8, 0.95] {
                let what = format!("{teeth} teeth of module {m}, bore {share} of the root");
                bends(&what, &gear(teeth, m, share * root, None));
            }
            for every in [2, 3, 6] {
                let wheel = gear(teeth, m, 0.2 * root, Some((0.8 * root, every)));
                bends(&format!("{teeth} teeth of module {m}, spokes"), &wheel);
            }
        }
    }
}
