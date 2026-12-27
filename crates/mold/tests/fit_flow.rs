//! MOLD-FLOW of the machine fit along the way inside the part, with the ratio of a test shot, and
//! with the straight line as fallback (CamCraftLabs#1471). Provenance: our own tests.

mod shapes;

use findings::Severity;
use mold::fit::{Feed, Fit, Flow, Job, Tables, check};
use shapes::cup;

const MORGAN: &str = "morgan-g100t";

fn job(machine: &str, material: &str, cavities: u32) -> Job {
    Job {
        process: "injection".into(),
        material: material.into(),
        machine: machine.into(),
        pull: [0.0, 0.0, 1.0],
        cavities,
        feed: Feed {
            volume_mm3: 3000.0,
            projected_mm2: 150.0,
        },
        block_mm: None,
        flow: None,
    }
}

fn close(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "got {got}, want {want}");
}

/// A closed U of 2 mm wall lying flat: arms 10 mm wide and 100 long, 20 mm apart. The way to the far
/// tip is 200.7 mm (tests/melt.rs), 100:1; straight through the air it is 36 mm, 18:1.
fn u() -> Vec<mold::mesh::Tri> {
    let (x, y) = ([0.0, 10.0, 30.0, 40.0], [0.0, 10.0, 100.0]);
    // Cells of the outline, 3 along X and 2 along Y: all but the gap.
    let solid = |i: i32, j: i32| (0..3).contains(&i) && (0..2).contains(&j) && (i, j) != (1, 1);
    let mut t = Vec::new();
    let mut quad = |q: [[f64; 3]; 4]| {
        t.push([q[0], q[1], q[2]]);
        t.push([q[0], q[2], q[3]]);
    };
    for i in 0..3i32 {
        for j in 0..2i32 {
            if !solid(i, j) {
                continue;
            }
            let (a, b) = (x[i as usize], x[i as usize + 1]);
            let (c, d) = (y[j as usize], y[j as usize + 1]);
            quad([[a, c, 2.0], [b, c, 2.0], [b, d, 2.0], [a, d, 2.0]]);
            quad([[a, c, 0.0], [a, d, 0.0], [b, d, 0.0], [b, c, 0.0]]);
            for (free, p, q) in [
                (!solid(i, j - 1), [a, c], [b, c]),
                (!solid(i + 1, j), [b, c], [b, d]),
                (!solid(i, j + 1), [b, d], [a, d]),
                (!solid(i - 1, j), [a, d], [a, c]),
            ] {
                if free {
                    let at = |p: [f64; 2], z| [p[0], p[1], z];
                    quad([at(p, 0.0), at(q, 0.0), at(q, 2.0), at(p, 2.0)]);
                }
            }
        }
    }
    t
}

/// MOLD-FLOW of the U in PP on the Morgan-Press, with the ratio of a test shot.
fn u_flow(measured: Option<f64>) -> (Fit, findings::Finding) {
    let mut j = job(MORGAN, "pp", 1);
    j.flow = Some(Flow {
        gate: [5.0, 100.0, 1.0],
        wall_mm: 2.0,
        measured,
    });
    let fit = check(&u(), &j, &Tables::shipped().expect("tables")).expect("check runs");
    let flow = fit.findings.iter().find(|f| f.rule_id == "MOLD-FLOW");
    let flow = flow.expect("MOLD-FLOW").clone();
    flow.validate().expect("shared form");
    (fit, flow)
}

#[test]
fn the_melt_goes_round_the_u_and_not_through_the_air() {
    let (fit, f) = u_flow(None);
    close(fit.flow_ratio.expect("ratio"), 100.35, 1.0);
    let m = fit.melt.as_ref().expect("the way inside");
    close(m.last[0].at[0], 40.0, 0.1);
    // Within PP's 300:1 at production pressure: a note, and a fill test decides.
    assert_eq!(f.severity, Severity::Note);
    assert_eq!(f.why.limit.as_deref(), Some("300:1"));
    for words in [
        "way inside the part",
        "a fill test decides. Last to fill",
        "(40.0, 100.0, ",
        "not a flow simulation: it knows no pressure and no cooling.",
    ] {
        assert!(f.what.contains(words), "no {words}: {}", f.what);
    }
    assert!(fit.notes.iter().all(|n| !n.starts_with("MOLD-FLOW")));
}

#[test]
fn the_ratio_of_a_test_shot_takes_the_place_of_the_production_limit() {
    let (_, f) = u_flow(Some(80.0));
    assert_eq!(f.severity, Severity::Costly);
    assert_eq!(f.why.limit.as_deref(), Some("80:1, measured"));
    assert!(
        f.what
            .contains("above the 80:1 that your own test shot reached (measured)")
    );
    let (_, f) = u_flow(Some(120.0));
    assert_eq!(f.severity, Severity::Note);
    assert!(
        f.what
            .contains("within the 120:1 that your own test shot reached (measured)")
    );
    assert!(!f.what.contains("production"), "{}", f.what);
    // Only the rule's source is named: the material's limit was not used.
    let (_, production) = u_flow(None);
    let doc = |f: &findings::Finding| f.why.source.document.clone().unwrap_or_default();
    assert!(doc(&production).len() > doc(&f).len());
    let mut j = job(MORGAN, "pp", 1);
    for bad in [0.0, -5.0, f64::NAN] {
        j.flow = Some(Flow {
            gate: [5.0, 100.0, 1.0],
            wall_mm: 2.0,
            measured: Some(bad),
        });
        let e = check(&u(), &j, &Tables::shipped().expect("tables")).expect_err("refused");
        assert!(e.contains("above zero"), "{e}");
    }
}

/// The cup of tests/shapes is five boxes that touch: faces inside the part.
#[test]
fn a_part_whose_mesh_does_not_allow_it_keeps_the_straight_line_and_says_so() {
    let mut j = job(MORGAN, "pp", 3);
    j.flow = Some(Flow {
        gate: [20.0, 15.0, 0.0],
        wall_mm: 2.0,
        measured: None,
    });
    let fit = check(&cup(), &j, &Tables::shipped().expect("tables")).expect("check runs");
    assert!(fit.melt.is_none());
    let note = fit.notes.iter().find(|n| n.starts_with("MOLD-FLOW"));
    let note = note.expect("a note");
    assert!(note.contains("faces inside the part"), "{note}");
    assert!(note.contains("can go through the air"), "{note}");
}
