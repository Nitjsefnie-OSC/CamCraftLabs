//! No thin feature and no second body is left out of the way of the melt (MOLD-FLOW,
//! CamCraftLabs#1471) without a word, and the fronts meet behind a blind hole with a thin floor.
//! Provenance: our own tests; the bodies are those of the reviews of PR #1472.

use mold::fit::{Feed, Flow, Job, Tables, check};
use mold::melt::{Miss, farther, melt};
use mold::mesh::Tri;

type V = [f64; 3];
const UP: V = [0.0, 0.0, 1.0];
const GATE: V = [0.0, 20.0, 1.0];

/// The faces of a box from `lo` to `hi`, looking out.
fn cube(lo: V, hi: V) -> Vec<Tri> {
    let p = |x: usize, y: usize, z: usize| {
        let c = [lo, hi];
        [c[x][0], c[y][1], c[z][2]]
    };
    let mut t = Vec::new();
    for [a, b, c, d] in [
        [p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)],
        [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
        [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
        [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
        [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
        [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
    ] {
        t.extend([[a, b, c], [a, c, d]]);
    }
    t
}

/// A plate 100 x 40 x 2 mm with a tail on its far edge, 10 mm long, `wide` wide, its middle at `y`.
fn tail(y: f64, wide: f64) -> Vec<Tri> {
    let (a, b) = (y - wide / 2.0, y + wide / 2.0);
    let out = [
        [0.0, 0.0],
        [100.0, 0.0],
        [100.0, a],
        [110.0, a],
        [110.0, b],
        [100.0, b],
        [100.0, 40.0],
        [0.0, 40.0],
    ];
    let tops = [
        [0, 1, 2],
        [0, 2, 5],
        [0, 5, 6],
        [0, 6, 7],
        [2, 3, 4],
        [2, 4, 5],
    ];
    let at = |k: usize, z: f64| [out[k][0], out[k][1], z];
    let mut t = Vec::new();
    for k in 0..out.len() {
        let m = (k + 1) % out.len();
        t.push([at(k, 0.0), at(m, 0.0), at(m, 2.0)]);
        t.push([at(k, 0.0), at(m, 2.0), at(k, 2.0)]);
    }
    for [a, b, c] in tops {
        t.push([at(a, 2.0), at(b, 2.0), at(c, 2.0)]);
        t.push([at(a, 0.0), at(c, 0.0), at(b, 0.0)]);
    }
    t
}

/// 100 mm of the 2 mm plate, then 10 mm of the tail: 100 / 2 + 10 / wide, wherever the tail lies
/// between the cells.
#[test]
fn a_thin_tail_is_always_the_last_place() {
    for wide in [0.05, 0.1, 0.3, 0.4, 0.5, 0.6] {
        for y in [19.3, 19.5, 19.7, 19.9, 19.95, 20.0] {
            let m = melt(&tail(y, wide), GATE, 2.0, UP).expect("a tail");
            let (by_hand, p) = (100.0 / 2.0 + 10.0 / wide, m.last[0]);
            let off = p.ratio / by_hand - 1.0;
            println!("{wide} wide at {y}: {:.1}, {:+.1} %", p.ratio, 100.0 * off);
            // Where the wall changes is known to half a cell, 0.5 mm here: 5 % of the longest tail.
            let error = if wide < 0.1 { 0.05 } else { 0.03 };
            assert!(off.abs() <= error, "{wide} wide at {y}: {p:?}");
            assert_eq!(p.at[0], 110.0, "{wide} wide at {y}");
        }
    }
}

/// A tail that no cell can follow takes the straight line, and is not left out.
#[test]
fn a_tail_too_thin_for_the_cells_is_named() {
    let found = melt(&tail(19.7, 0.0002), GATE, 2.0, UP);
    assert_eq!(found.err(), Some(Miss::Thin));
}

#[test]
fn a_second_body_is_named_however_small_and_however_near() {
    let plate = cube([0.0; 3], [100.0, 40.0, 2.0]);
    assert!(melt(&plate, GATE, 2.0, UP).is_ok());
    for (at, size) in [
        ([200.0, 20.0, 0.0], 1.0),
        ([100.2, 20.0, 0.5], 1.0),
        ([50.0, 20.0, 2.1], 0.2),
        ([50.0, 20.0, 2.01], 0.02),
    ] {
        let mut two = plate.clone();
        two.extend(cube(at, at.map(|x| x + size)));
        let found = melt(&two, GATE, 2.0, UP);
        assert_eq!(found.err(), Some(Miss::Thin), "{size} mm at {at:?}");
    }
}

/// A plate 60 x 40 x 5 mm with a square blind hole of 10 mm in the middle, on a floor `floor` thick.
fn blind(floor: f64) -> Vec<Tri> {
    let ring = |x: [f64; 2], y: [f64; 2], z: f64| {
        [
            [x[0], y[0], z],
            [x[1], y[0], z],
            [x[1], y[1], z],
            [x[0], y[1], z],
        ]
    };
    let out = |z| ring([0.0, 60.0], [0.0, 40.0], z);
    let hole = |z| ring([25.0, 35.0], [15.0, 25.0], z);
    let mut t = Vec::new();
    let mut quad = |a: V, b: V, c: V, d: V| t.extend([[a, b, c], [a, c, d]]);
    let (foot, top, edge, base) = (out(0.0), out(5.0), hole(5.0), hole(floor));
    quad(foot[0], foot[3], foot[2], foot[1]);
    quad(base[0], base[1], base[2], base[3]);
    for k in 0..4 {
        let m = (k + 1) % 4;
        quad(foot[k], foot[m], top[m], top[k]);
        quad(base[m], base[k], edge[k], edge[m]);
        quad(top[k], top[m], edge[m], edge[k]);
    }
    t
}

/// Over a floor of 1 mm the way is 10 / 1 = 10. Round the hole it is at most 20 / 5 = 4, so the
/// fronts meet behind it. Over a floor of 2.4 mm it is 4.2 against at most 4 from corner to corner,
/// and over 4 mm it is the quicker one: 2.5.
#[test]
fn the_fronts_meet_behind_a_blind_hole_when_its_floor_is_slow() {
    let m = melt(&blind(1.0), GATE, 5.0, UP).expect("a blind hole");
    let [w] = m.weld_lines.as_slice() else {
        panic!("{:?}", m.weld_lines);
    };
    println!("{w:?}");
    assert!((w.hole[0] - 30.0).abs() < 1.0 && (w.hole[1] - 20.0).abs() < 1.0);
    // Behind the hole, on the line from the gate through its middle, out to the edge.
    assert!((34.0..38.0).contains(&w.from[0]) && (w.from[1] - 20.0).abs() < 2.0);
    assert!(w.to[0] > 57.0 && (w.to[1] - 20.0).abs() < 2.0, "{w:?}");
    let quick = melt(&blind(4.0), GATE, 5.0, UP).expect("a shallow hole");
    assert!(quick.weld_lines.is_empty(), "{:?}", quick.weld_lines);
}

/// The weld lines come from the way alone: a plastic without a flow ratio has them too.
#[test]
fn a_material_without_a_flow_ratio_keeps_the_weld_lines() {
    let mut tables = Tables::shipped().expect("tables");
    let abs = tables.materials.rows.get_mut("abs").expect("abs");
    abs.values.remove("flow_ratio").expect("a ratio");
    let job = Job {
        process: "injection".into(),
        material: "abs".into(),
        machine: "tormach".into(),
        pull: UP,
        cavities: 1,
        feed: Feed::default(),
        block_mm: None,
        flow: Some(Flow {
            gate: GATE,
            wall_mm: 5.0,
            measured: None,
        }),
    };
    let fit = check(&blind(1.0), &job, &tables).expect("the check runs");
    let ids: Vec<&str> = fit.findings.iter().map(|f| f.rule_id.as_str()).collect();
    assert!(!ids.contains(&"MOLD-FLOW"), "{ids:?}");
    assert_eq!(ids.iter().filter(|id| **id == "MOLD-GATE").count(), 1);
}

/// For several cavities the ways from both gates are worked out once, and are those of `melt`.
#[test]
fn the_farther_gate_comes_with_its_ways() {
    let t = tail(20.0, 0.5);
    let (near, far) = ([100.0, 30.0, 1.0], GATE);
    for (a, b) in [(near, far), (far, near)] {
        let (gate, found) = farther(&t, 2.0, UP, a, b);
        assert_eq!(gate, far);
        let (found, alone) = (
            found.expect("a way"),
            melt(&t, far, 2.0, UP).expect("a way"),
        );
        assert_eq!(found.last, alone.last);
    }
    let mut two = t.clone();
    two.extend(cube([200.0, 20.0, 0.0], [201.0, 21.0, 1.0]));
    let (gate, found) = farther(&two, 2.0, UP, near, far);
    assert_eq!((gate, found.err()), (far, Some(Miss::Thin)));
}
