//! The way of the melt inside the part for MOLD-FLOW (CamCraftLabs#1471), on bodies whose way
//! is known by hand: a plate (the way is the straight diagonal), a U (the way goes down one arm,
//! across the base and up the other, never through the air), a ring with a hole (the fronts meet
//! behind the hole and the places that fill last are there), and a step in thickness (the ratio
//! is added up piece by piece: the thin half at its wall, the thick half at its own). The
//! straight line is kept, and the check says so, when the mesh does not allow the way.
//! Provenance: our own tests on our own bodies.

use mold::fit::{Feed, Flow, Job, Tables, check};
use mold::melt;
use mold::mesh::Tri;
use std::time::Instant;

const PULL: [f64; 3] = [0.0, 0.0, 1.0];

/// A closed body over a rectangular cell grid: every cell holds material of the thickness `h(i, j)`
/// (0: no material), from z = 0 up to z = its thickness, with vertical faces where the thickness
/// changes or the material ends. The rays of [`mold::melt`] cross only horizontal faces, so the
/// body reads as solid whatever the winding of these triangles.
fn body(nx: usize, ny: usize, cell: f64, h: &dyn Fn(usize, usize) -> f64) -> Vec<Tri> {
    let mut out: Vec<Tri> = Vec::new();
    let mut tri = |a: [f64; 3], b: [f64; 3], c: [f64; 3]| out.push([a, b, c]);
    let at = |i: usize, j: usize, z: f64| [i as f64 * cell, j as f64 * cell, z];
    for i in 0..nx {
        for j in 0..ny {
            let th = h(i, j);
            if th <= 0.0 {
                continue;
            }
            // The top at z = th and the bottom at z = 0.
            tri(at(i, j, th), at(i + 1, j, th), at(i + 1, j + 1, th));
            tri(at(i, j, th), at(i + 1, j + 1, th), at(i, j + 1, th));
            tri(at(i, j, 0.0), at(i, j + 1, 0.0), at(i + 1, j + 1, 0.0));
            tri(at(i, j, 0.0), at(i + 1, j + 1, 0.0), at(i + 1, j, 0.0));
            // The four sides: a face where the neighbour is thinner or absent, from the thinner
            // thickness up to the thicker one.
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (ki, kj) = (i as i64 + di, j as i64 + dj);
                let other = if (0..nx as i64).contains(&ki) && (0..ny as i64).contains(&kj) {
                    h(ki as usize, kj as usize)
                } else {
                    0.0
                };
                if other >= th {
                    continue;
                }
                let (z0, z1) = (other, th);
                match (di, dj) {
                    (1, 0) => {
                        // The face at x = (i+1) cell, facing +x.
                        tri(at(i + 1, j, z0), at(i + 1, j + 1, z0), at(i + 1, j + 1, z1));
                        tri(at(i + 1, j, z0), at(i + 1, j + 1, z1), at(i + 1, j, z1));
                    }
                    (-1, 0) => {
                        // The face at x = i cell, facing -x.
                        tri(at(i, j, z0), at(i, j, z1), at(i, j + 1, z1));
                        tri(at(i, j, z0), at(i, j + 1, z1), at(i, j + 1, z0));
                    }
                    (0, 1) => {
                        // The face at y = (j+1) cell, facing +y.
                        tri(at(i + 1, j + 1, z0), at(i, j + 1, z0), at(i, j + 1, z1));
                        tri(at(i + 1, j + 1, z0), at(i, j + 1, z1), at(i + 1, j + 1, z1));
                    }
                    _ => {
                        // The face at y = j cell, facing -y.
                        tri(at(i, j, z0), at(i + 1, j, z0), at(i + 1, j, z1));
                        tri(at(i, j, z0), at(i + 1, j, z1), at(i, j, z1));
                    }
                }
            }
        }
    }
    out
}

fn job(gate: [f64; 3], wall: f64) -> Job {
    Job {
        process: "injection".into(),
        material: "pp".into(),
        machine: "morgan-g100t".into(),
        pull: PULL,
        cavities: 1,
        feed: Feed::default(),
        block_mm: None,
        flow: Some(Flow {
            gate,
            wall_mm: wall,
            measured: None,
        }),
    }
}

fn fit(tris: &[Tri], j: &Job) -> mold::fit::Fit {
    let t = Tables::shipped().expect("tables");
    check(tris, j, &t).expect("check runs")
}

fn close(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "got {got}, want {want}");
}

/// A plate 100 x 40 x 2 mm: the way from a gate at one corner to the far corner is the straight
/// diagonal, sqrt(99^2 + 39^2) = 106.41 mm, on a 2 mm wall 53.2:1.
#[test]
fn a_plate_reads_the_straight_diagonal() {
    let tris = body(50, 20, 2.0, &|_, _| 2.0);
    let w = melt::way(&tris, [1.0, 1.0, 1.0], 2.0, PULL).expect("the way");
    let len = w.fill.length[w.worst];
    let ratio = w.fill.ratio[w.worst];
    // The staircase of the grid is never short of the straight line and, on a diagonal, up to
    // about a tenth long: here it reads 115.5 mm for a 106.4 mm straight (8.5 %).
    let straight = 99.0f64.hypot(39.0);
    assert!(len >= straight, "{len} is under the straight {straight}");
    assert!(
        len <= 1.10 * straight,
        "{len} is over the tenth of the grid"
    );
    assert!(ratio >= straight / 2.0 && ratio <= 1.10 * straight / 2.0);
    // The farthest corner is the place it reaches hardest.
    let at = w.fill.grid.centre(w.worst);
    assert!(at[0] > 90.0 && at[1] > 30.0, "{at:?}");
}

/// A U 100 x 60 mm with 10 mm arms and a 20 mm base, 2 mm thick: from a gate at the tip of the
/// left arm the way goes down the arm, across the base and up the other arm, about 165 mm; the
/// straight line through the air is 90 mm.
#[test]
fn a_u_is_walked_around_not_through_its_opening() {
    let tris = body(50, 30, 2.0, &|i, j| {
        if j < 10 || !(5..45).contains(&i) {
            2.0
        } else {
            0.0
        }
    });
    let straight = 90.0;
    let w = melt::way(&tris, [5.0, 57.0, 1.0], 2.0, PULL).expect("the way");
    let len = w.fill.length[w.worst];
    // Down 37, across 90, up 38: about 165 mm the long way round; the grid may add a little.
    assert!(len >= 1.7 * straight, "{len} reads the way through the air");
    assert!(len <= 1.15 * 165.0, "{len} is too long for the U");
    // The worst place is the tip of the far arm, not a point across the opening.
    let at = w.fill.grid.centre(w.worst);
    assert!(at[0] > 85.0 && at[1] > 50.0, "{at:?}");
}

/// A ring: a plate 80 x 60 x 2 mm with a D20 hole at its middle. The fronts part at the hole and
/// meet behind it; the places that fill last are there.
#[test]
fn a_ring_meets_behind_its_hole() {
    let tris = body(40, 30, 2.0, &|i, j| {
        let (x, y) = ((i as f64 + 0.5) * 2.0, (j as f64 + 0.5) * 2.0);
        if (x - 40.0).hypot(y - 30.0) < 10.0 {
            0.0
        } else {
            2.0
        }
    });
    let f = fit(&tris, &job([2.0, 30.0, 1.0], 2.0));
    let notes = f.notes.join("\n");
    assert!(notes.contains("two fronts meet"), "no meeting: {notes}");
    assert!(
        notes.contains("behind an opening of about 20"),
        "no hole behind the meeting: {notes}"
    );
    assert!(
        notes.contains("the places that fill last"),
        "no last places: {notes}"
    );
    // The last places are behind the hole, past its far side at x = 50.
    for line in notes
        .lines()
        .filter(|l| l.contains("places that fill last"))
    {
        for place in line.split("; ").skip(1) {
            let x: f64 = place
                .trim_start_matches('(')
                .split(',')
                .next()
                .expect("a place")
                .parse()
                .expect("a number");
            assert!(x > 45.0, "a last place in front of the hole: {place}");
        }
    }
}

/// A step in thickness: a strip 100 x 4 mm, 2 mm thick over the first 50 mm and 4 mm over the
/// rest. The way is forced straight; the ratio is added up piece by piece: 49 mm at 2 mm and
/// 50 mm at 4 mm, 24.5 + 12.5 = 37:1, where the straight line on the nominal wall reads 50:1.
#[test]
fn a_step_in_thickness_adds_the_ratio_piece_by_piece() {
    let tris = body(50, 2, 2.0, &|i, _| if i < 25 { 2.0 } else { 4.0 });
    let w = melt::way(&tris, [1.0, 2.0, 1.0], 2.0, PULL).expect("the way");
    let ratio = w.fill.ratio[w.worst];
    close(ratio, 37.0, 0.12 * 37.0);
    // The fit reads the same ratio and says it is geometry, not a flow simulation.
    let f = fit(&tris, &job([1.0, 2.0, 1.0], 2.0));
    close(f.flow_ratio.expect("ratio"), ratio, 1e-9);
    let notes = f.notes.join("\n");
    assert!(notes.contains("no flow simulation"), "{notes}");
    assert!(notes.contains("grid of"), "{notes}");
}

/// A measured ratio takes the place of the production limit and is named as measured.
#[test]
fn a_measured_ratio_takes_the_place_of_the_production_limit() {
    let tris = body(50, 20, 2.0, &|_, _| 2.0);
    let mut j = job([1.0, 20.0, 1.0], 2.0);
    // The plate reads about 51:1; a shot that reached 80:1 is above it nowhere, one that
    // reached 45:1 is above it.
    j.flow.as_mut().unwrap().measured = Some(80.0);
    let f = fit(&tris, &j);
    let flow: Vec<_> = f
        .findings
        .iter()
        .filter(|x| x.rule_id == "MOLD-FLOW")
        .collect();
    assert_eq!(flow.len(), 1);
    assert!(
        flow[0]
            .what
            .contains("test shot reached on your own press and plastic"),
        "{}",
        flow[0].what
    );
    assert_eq!(flow[0].why.limit.as_deref(), Some("80:1"));
    j.flow.as_mut().unwrap().measured = Some(45.0);
    let f = fit(&tris, &j);
    let flow: Vec<_> = f
        .findings
        .iter()
        .filter(|x| x.rule_id == "MOLD-FLOW")
        .collect();
    assert_eq!(flow.len(), 1);
    assert!(
        flow[0]
            .what
            .contains("above the 45:1 that a test shot reached"),
        "{}",
        flow[0].what
    );
}

/// A mesh that does not allow the way keeps the straight line, and the check says so: an open
/// sheet gives no solid inside.
#[test]
fn an_open_mesh_keeps_the_straight_line_and_says_so() {
    // The top faces of a 100 x 40 x 2 box only: every column crosses the sheet once, so the
    // grid finds no inside.
    let mut tris = body(50, 20, 2.0, &|_, _| 2.0);
    tris.retain(|[a, b, c]| {
        let z = |p: [f64; 3]| p[2];
        z(*a) > 0.0 && z(*b) > 0.0 && z(*c) > 0.0
    });
    let j = job([1.0, 20.0, 1.0], 2.0);
    let f = fit(&tris, &j);
    let notes = f.notes.join("\n");
    assert!(
        notes.contains("straight line from the gate is kept"),
        "{notes}"
    );
    assert!(notes.contains("no solid inside"), "{notes}");
    // The straight line from the gate to the far corner: sqrt(99^2 + 20^2 + 1^2) = 101.0 mm.
    close(f.flow_ratio.expect("ratio"), 101.0 / 2.0, 0.05);
}

/// A normal part takes under two seconds: a 200 x 150 x 4 mm plate with a D30 hole, on the
/// grid of half its wall.
#[test]
fn a_normal_part_takes_under_two_seconds() {
    let tris = body(80, 60, 2.5, &|i, j| {
        let (x, y) = ((i as f64 + 0.5) * 2.5, (j as f64 + 0.5) * 2.5);
        if (x - 100.0).hypot(y - 75.0) < 15.0 {
            0.0
        } else {
            4.0
        }
    });
    let start = Instant::now();
    let w = melt::way(&tris, [2.0, 75.0, 1.0], 4.0, PULL).expect("the way");
    let took = start.elapsed();
    assert!(w.fill.reach() > 0.9, "reach {}", w.fill.reach());
    println!("{} triangles: {took:?}", tris.len());
    assert!(took.as_secs_f64() < 2.0, "{took:?} for a normal part");
}
