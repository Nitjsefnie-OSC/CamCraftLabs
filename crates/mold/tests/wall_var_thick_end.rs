//! MOLD-WALL-VAR (CamCraftLabs#1322, review of CamCraftLabs#1405): the thick end of a plate keeps its
//! finding also when its step has draft and a fillet, or the edges of its top are rounded, as on a
//! molded part. A fillet widens the foot of a band and a round narrows its top, and neither is
//! the slope of a low rim. The sweep prints each case: run it on two commits and compare.
//! Provenance: our own test geometry.
mod turned_parts;

use mold::Settings;
use turned_parts::{prism, turned};

/// The end of a plate 40 mm long.
#[derive(Debug, Clone, Copy)]
struct End {
    plate: f64,
    /// How long the end is at its foot, and how much higher than the plate.
    long: f64,
    up: f64,
    /// Degrees of the step.
    draft: f64,
    /// The radius at the foot of the step, and at the edges of the top.
    fillet: f64,
    round: f64,
    /// Both edges of the top are rounded, and not only the one over the step.
    both: bool,
}

/// Points of the arc about `c`, from `from` to `to` degrees.
fn arc(c: [f64; 2], r: f64, from: f64, to: f64) -> Vec<[f64; 2]> {
    if r == 0.0 {
        return vec![c];
    }
    let at = |k: i32| (from + (to - from) * f64::from(k) / 8.0).to_radians();
    (0..=8)
        .map(|k| [c[0] + r * at(k).cos(), c[1] + r * at(k).sin()])
        .collect()
}

/// The section, from x = 4 to 44; None when the fillet and the round do not both fit on the step.
fn section(e: End) -> Option<Vec<[f64; 2]>> {
    let (r, q, lean) = (e.fillet, e.round, e.draft.to_radians());
    let on_step = |z: f64| 44.0 - e.long + lean.tan() * z;
    let foot = [on_step(r) - r / lean.cos(), e.plate + r];
    let head = [on_step(e.up - q) + q / lean.cos(), e.plate + e.up - q];
    if r * (1.0 - lean.sin()) > e.up - q * (1.0 - lean.sin()) + 1e-9 {
        return None;
    }
    let mut out = vec![[4.0, 0.0], [44.0, 0.0]];
    let outer = if e.both { q } else { 0.0 };
    out.extend(arc(
        [44.0 - outer, e.plate + e.up - outer],
        outer,
        0.0,
        90.0,
    ));
    out.extend(arc(head, q, 90.0, 180.0 - e.draft));
    out.extend(arc(foot, r, -e.draft, -90.0));
    out.push([4.0, e.plate]);
    out.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9);
    Some(out)
}

/// The MOLD-WALL-VAR findings as their measured texts, straight or turned at 96 steps.
fn findings(outline: &[[f64; 2]], round: bool, pull: [f64; 3]) -> Vec<String> {
    let part = if round {
        turned(outline, 96)
    } else {
        prism(outline, 20.0)
    };
    let s = Settings {
        material: "pp".into(),
        spacing: 1.0,
        pull,
        ..Settings::default()
    };
    let c = mold::check("part", &part, &s).expect("check");
    let all = c.report.findings.iter();
    all.filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

const Z: [f64; 3] = [0.0, 0.0, 1.0];
const X: [f64; 3] = [1.0, 0.0, 0.0];

/// The ends that the review of CamCraftLabs#1405 found without their finding.
#[test]
fn a_thick_end_with_a_fillet_or_a_round_keeps_its_finding() {
    let end = |plate, long, up, draft, fillet, round| End {
        plate,
        long,
        up,
        draft,
        fillet,
        round,
        both: false,
    };
    let ends = [
        (end(3.0, 4.5, 2.0, 0.0, 1.0, 0.0), false, "3.00 to 5.00 mm"),
        (end(3.0, 4.5, 2.0, 3.0, 1.0, 0.0), false, "3.00 to 5.00 mm"),
        (end(3.0, 4.5, 2.0, 1.0, 1.0, 0.0), true, "3.00 to 5.00 mm"),
        (end(2.0, 2.85, 1.0, 0.0, 0.0, 0.3), false, "2.00 to 3.00 mm"),
        (end(1.5, 2.5, 1.0, 0.0, 0.0, 0.3), false, "1.50 to 2.50 mm"),
        (end(2.0, 3.0, 1.5, 0.0, 1.0, 0.0), true, "2.00 to 3.50 mm"),
        (end(2.5, 3.5, 1.5, 3.0, 0.75, 0.0), true, "2.50 to 4.00 mm"),
    ];
    std::thread::scope(|s| {
        for (e, round, want) in ends {
            s.spawn(move || {
                let outline = section(e).expect("the radii fit");
                for pull in [Z, X] {
                    let found = findings(&outline, round, pull);
                    assert_eq!(found.len(), 1, "{e:?}, turned {round}: {found:?}");
                    assert!(found[0].contains(want), "{e:?}, turned {round}: {found:?}");
                }
            });
        }
    });
}

/// Turned ends with a small chamfer at the foot of the step, or with the top edge over the step
/// rounded in two straight pieces: pulled along x they lost their finding, or a part of its range,
/// while a taper had to lead up to the region from a thinner wall.
#[test]
fn a_turned_end_with_a_small_chamfer_or_a_coarse_round_keeps_its_finding() {
    let ends: [(&str, &[[f64; 2]], &str); 3] = [
        (
            "chamfer 0.3 mm",
            &[
                [4.0, 0.0],
                [44.0, 0.0],
                [44.0, 3.5],
                [41.0, 3.5],
                [41.0, 2.3],
                [40.7, 2.0],
                [4.0, 2.0],
            ],
            "2.00 to 3.50 mm",
        ),
        (
            "round 0.45 mm",
            &[
                [4.0, 0.0],
                [44.0, 0.0],
                [44.0, 3.5],
                [41.45, 3.5],
                [41.1318, 3.3682],
                [41.0, 3.05],
                [41.0, 2.0],
                [4.0, 2.0],
            ],
            "2.00 to 3.50 mm",
        ),
        (
            "round 0.6 mm",
            &[
                [4.0, 0.0],
                [44.0, 0.0],
                [44.0, 5.0],
                [40.1, 5.0],
                [39.6757, 4.8243],
                [39.5, 4.4],
                [39.5, 3.0],
                [4.0, 3.0],
            ],
            "3.00 to 5.00 mm",
        ),
    ];
    std::thread::scope(|s| {
        for (name, outline, want) in ends {
            s.spawn(move || {
                let found = findings(outline, true, X);
                assert_eq!(found.len(), 1, "{name}: {found:?}");
                assert!(found[0].contains(want), "{name}: {found:?}");
            });
        }
    });
}

/// Every case on its line, for a comparison of two commits:
/// `cargo test --release -p mold --test wall_var_thick_end -- --ignored --nocapture`.
#[test]
#[ignore = "a sweep to compare two commits with"]
fn sweep() {
    let sizes = [
        (1.5, 2.5, 1.0),
        (2.0, 2.85, 1.0),
        (2.0, 3.0, 1.5),
        (2.0, 4.0, 2.0),
        (2.5, 3.5, 1.5),
        (3.0, 4.5, 2.0),
        (3.0, 4.0, 1.2),
    ];
    let mut cases = Vec::new();
    for (plate, long, up) in sizes {
        for draft in [0.0, 1.0, 3.0, 5.0] {
            for fillet in [0.0, 0.25, 0.5, 0.75, 1.0] {
                for (round, both) in [(0.0, false), (0.3, false), (0.3, true)] {
                    let e = End {
                        plate,
                        long,
                        up,
                        draft,
                        fillet,
                        round,
                        both,
                    };
                    cases.extend(section(e).map(|o| (e, o)));
                }
            }
        }
    }
    let lines = std::thread::scope(|s| {
        let parts = cases.chunks(cases.len().div_ceil(6));
        let jobs = parts.map(|some| {
            s.spawn(move || {
                let mut out = Vec::new();
                for (e, o) in some {
                    for (round, pull) in [(false, Z), (false, X), (true, Z), (true, X)] {
                        let found = findings(o, round, pull);
                        out.push(format!("{e:?} turned {round} pull {pull:?}: {found:?}"));
                    }
                }
                out
            })
        });
        let jobs: Vec<_> = jobs.collect();
        let done = jobs.into_iter().map(|j| j.join().expect("a sweep thread"));
        done.collect::<Vec<_>>().concat()
    });
    println!("{}", lines.join("\n"));
}
