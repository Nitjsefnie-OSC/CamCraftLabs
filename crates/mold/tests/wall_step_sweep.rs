//! The sweep of generated arm parts for CamCraftLabs#1342: one low arm moves the middle of the
//! surface when the part has no round face, and the wall step then gave a row per arm. The ignored
//! test prints one line per part (the arms, the low arm, the width, the wall, the heights, the
//! ramp, the late ramp, the rows and their texts), so that two commits can be compared line by
//! line: `cargo test --release -p mold --test wall_step_sweep -- --ignored --nocapture`.
//! Provenance: our own test parts, as the sweep of CamCraftLabs#1184.

use machinability::brep::Brep;
use mold::Settings;

#[path = "support/ribbed_plate.rs"]
#[allow(dead_code)]
mod ribbed_plate;
use ribbed_plate::{add_moved, prism, turned};

fn empty() -> Brep {
    Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    }
}

/// `n` arms of `width`, evenly spaced about Z, each a step of its height over a `wall` thick arm
/// with a ramp of `ramp` run; the low arm's ramp starts `late` mm further out.
fn part_of(
    n: usize,
    low: usize,
    width: f64,
    wall: f64,
    heights: (f64, f64),
    ramp: f64,
    late: f64,
) -> Brep {
    let outline = |k: usize| {
        let height = if k == low { heights.1 } else { heights.0 };
        let t = wall + height;
        let x = wall + ramp + if k == low { late } else { 0.0 };
        vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, t],
            [x, t],
            [wall + if k == low { late } else { 0.0 }, wall],
            [0.0, wall],
        ]
    };
    let start = f64::max(20.0, width + 5.0);
    let mut part = empty();
    for k in 0..n {
        let corners: Vec<_> = outline(k).iter().map(|p| (*p, 0.0)).collect();
        let mut arm = empty();
        add_moved(&mut arm, &prism(&corners, width), [start, 0.0, 0.0]);
        let turn = 360.0 / n as f64 * k as f64;
        add_moved(&mut part, &turned(&arm, turn, 0.0), [0.0; 3]);
    }
    part
}

/// The tolerance of a step at a wall of this thin (mm), as `refine::tolerance`.
fn tolerance(wall: f64) -> f64 {
    0.1 + 0.1 * wall
}

/// The number of arms, the low arm, the width, the wall, the heights, the ramp and the late ramp.
type Case = (usize, usize, f64, f64, (f64, f64), f64, f64);

/// The line of one part, with its rows.
fn line((n, low, width, wall, heights, ramp, late): Case) -> String {
    let part = part_of(n, low, width, wall, heights, ramp, late);
    let c = mold::check("arms", &part, &Settings::default())
        .unwrap_or_else(|e| panic!("the part checks: {e}"));
    let all = c.report.findings.iter();
    let rows: Vec<&str> = all
        .filter(|f| f.rule_id == "MOLD-WALL-UNIFORM")
        .map(|f| f.what.as_str())
        .collect();
    // The arms are one step by the rule's own measure when the step is over the tolerance at every
    // arm, the low one included.
    let one_step = heights.1 > tolerance(wall);
    format!(
        "SWEEP n={n} low={low} width={width} wall={wall} heights=({},{}) ramp={ramp} late={late} one_step={one_step} rows={}: {}",
        heights.0,
        heights.1,
        rows.len(),
        rows.join(" | ")
    )
}

/// One line per part of the sweep, in one order, on all the cores.
#[test]
#[ignore = "a sweep to compare two commits; prints one line per run"]
fn the_sweep_of_generated_arm_parts() {
    // 3 to 6 arms, one low arm at each position, 4 to 40 mm wide, two walls, four pairs of
    // heights, two ramps, the low arm's ramp 0 to 0.2 mm later: 6048 parts, as the sweep of
    // CamCraftLabs#1184.
    let mut cases: Vec<Case> = Vec::new();
    for n in [3usize, 4, 5, 6] {
        for low in 0..n {
            for width in [4.0, 8.0, 12.0, 16.0, 20.0, 25.0, 40.0] {
                for wall in [2.0, 3.0] {
                    for heights in [(0.4, 0.25), (0.4, 0.3), (0.45, 0.4), (0.5, 0.45)] {
                        for ramp in [0.4, 0.8] {
                            for late in [0.0, 0.1, 0.2] {
                                cases.push((n, low, width, wall, heights, ramp, late));
                            }
                        }
                    }
                }
            }
        }
    }
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    // Each thread takes every `cores`-th part, so that the wide and the narrow ones are shared out.
    let share = |t: usize| -> Vec<(usize, String)> {
        let own = cases.iter().enumerate().skip(t).step_by(cores);
        own.map(|(i, &case)| (i, line(case))).collect()
    };
    let mut lines: Vec<(usize, String)> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..cores)
            .map(|t| {
                s.spawn({
                    let share = &share;
                    move || share(t)
                })
            })
            .collect();
        let done = threads.into_iter();
        done.flat_map(|t| t.join().expect("the parts check"))
            .collect()
    });
    lines.sort_unstable();
    for (_, line) in lines {
        println!("{line}");
    }
}
