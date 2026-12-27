//! CAST-THIN-SAND (CamCraftLabs#1406): the sand between two metal faces that is thinner than the
//! metal on each side of it. It speaks for thick ribs close together, a slot and a round gap,
//! names the place in the sand, and is silent for common parts, wide gaps, holes and grooves.
//! Provenance: our own test parts; the thicknesses are those of the drawings.

mod common;
#[allow(dead_code)]
#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, brep, cut_box, face};
use findings::{Finding, Severity};
use machinability::brep::{Brep, Face};
use machinability::geom::Mesh;
use machinability::reader;
use mold::Settings;
use mold::cast_sand::{Place, places};
use mold::check::Check;
use mold::sample::Field;
use std::f64::consts::PI;

const RULE: &str = "CAST-THIN-SAND";

fn check(part: &Brep, process: &str) -> Check {
    let s = Settings {
        process: process.into(),
        material: "aluminium-a356".into(),
        pull: [0.0, 0.0, 1.0],
        ..Settings::default()
    };
    mold::check("part", part, &s).expect("check")
}

fn thin(part: &Brep) -> Vec<Finding> {
    let all = check(part, "gravity-sand").report.findings.into_iter();
    all.filter(|f| f.rule_id == RULE).collect()
}

/// A plate 80 x `long` x 10 with ribs 30 mm high along Y: `n` ribs `wide` thick, `gap` apart.
fn ribs(n: usize, wide: f64, gap: f64, long: f64) -> Brep {
    let all = n as f64 * wide + (n - 1) as f64 * gap;
    let cuts: Vec<(P, P)> = (0..n - 1)
        .map(|k| {
            let x = wide + k as f64 * (wide + gap);
            ([x, 0.0, 10.0], [x + gap, long, 40.0])
        })
        .collect();
    cut_box([all, long, 40.0], &cuts)
}

/// The part turned about Z by some degrees.
fn turned(mut part: Brep, degrees: f64) -> Brep {
    let (s, c) = degrees.to_radians().sin_cos();
    for p in part.faces.iter_mut().flat_map(|f| &mut f.vertices) {
        *p = [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
    }
    part
}

/// A ring and a round post in it on a plate 10 mm thick, 40 mm high in all, each round of 48
/// flats: the post has the radius `post`, the ring goes from `inner` to `outer`.
fn round_gap(post: f64, inner: f64, outer: f64) -> Brep {
    const N: usize = 48;
    let at = |r: f64, z: f64, k: usize| {
        let a = 2.0 * PI * k as f64 / N as f64;
        [r * a.cos(), r * a.sin(), z]
    };
    // The outline from the axis under the plate to the axis on top of the post.
    let line = [
        (0.0, 0.0),
        (outer, 0.0),
        (outer, 40.0),
        (inner, 40.0),
        (inner, 10.0),
        (post, 10.0),
        (post, 40.0),
        (0.0, 40.0),
    ];
    let faces = line.windows(2).enumerate().map(|(id, w)| {
        let ring = |p: (f64, f64)| (0..N).map(move |k| at(p.0, p.1, k));
        let vertices: Vec<P> = ring(w[0]).chain(ring(w[1])).collect();
        let quads = (0..N).flat_map(|k| {
            let j = (k + 1) % N;
            [[k, j, N + j], [k, N + j, N + k]]
        });
        // On the axis a ring is a point, and one of the two triangles has no area.
        let flat = |t: &[usize; 3]| {
            let p = t.map(|k| vertices[k]);
            p[0] != p[1] && p[1] != p[2] && p[2] != p[0]
        };
        let triangles = quads.filter(flat).collect();
        face(id, vertices.clone(), triangles)
    });
    brep(faces.collect())
}

#[test]
fn sand_between_two_thick_ribs_gets_a_vent_and_costs_nothing() {
    for degrees in [0.0, 20.0, 45.0] {
        let part = turned(ribs(2, 12.0, 6.0, 80.0), degrees);
        let c = check(&part, "gravity-sand");
        let f = thin(&part);
        assert_eq!(f.len(), 1, "{degrees} deg: {f:?}");
        assert_eq!(f[0].severity, Severity::Note);
        assert!(f[0].what.contains("is 6.0 mm thick"), "{}", f[0].what);
        assert!(f[0].what.contains("at least 12.0 mm"), "{}", f[0].what);
        let fix = &f[0].suggestions[0].fix;
        assert!(fix.starts_with("Push a vent into the sand near ("), "{fix}");
        // The place of the vent is in the sand: between the ribs and above the plate.
        let mark = c.marks.iter().find(|m| m.rule_id == RULE).expect("a mark");
        assert_eq!(mark.faces.len(), 2);
        let (s, cos) = f64::to_radians(-degrees).sin_cos();
        let x = cos * mark.at[0] - s * mark.at[1];
        assert!((x - 15.0).abs() < 0.1, "{degrees} deg: {:?}", mark.at);
        assert!(mark.at[2] > 10.0 && mark.at[2] < 40.0, "{:?}", mark.at);
        // No points: the score is that of the same check without the note.
        let rest: Vec<Finding> = {
            let all = c.report.findings.iter();
            all.filter(|f| f.rule_id != RULE).cloned().collect()
        };
        let weights = mold::score::weights().expect("weights");
        assert_eq!(c.rating.score, mold::score::rate(&rest, &weights).score);
    }
}

#[test]
fn many_gaps_are_one_note_that_names_some_of_them() {
    let f = thin(&ribs(3, 12.0, 6.0, 60.0));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].why.text.ends_with(" too."), "{}", f[0].why.text);
    assert!(!f[0].why.text.contains("more places"), "{}", f[0].why.text);
    let f = thin(&ribs(7, 12.0, 6.0, 40.0));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].why.text.ends_with("and at more places too."),
        "{}",
        f[0].why.text
    );
}

#[test]
fn a_blind_slot_and_a_round_gap_are_thin_sand() {
    // A slot 5 x 40, 25 deep, in a block.
    let slot = ([30.0, 20.0, 15.0], [35.0, 60.0, 40.0]);
    let f = thin(&cut_box([65.0, 80.0, 40.0], &[slot]));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].what.contains("is 5.0 mm thick"), "{}", f[0].what);
    let f = thin(&round_gap(15.0, 21.0, 33.0));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].what.contains("is 6.0 mm thick"), "{}", f[0].what);
    assert!(f[0].what.contains("at least 12."), "{}", f[0].what);
}

/// The faces in the plane `x` as one face, as a CAD part has them.
fn one_wall(part: Brep, x: f64) -> Brep {
    let flat = |f: &Face| f.vertices.iter().all(|p| (p[0] - x).abs() < 1e-9);
    let (wall, mut rest): (Vec<Face>, Vec<Face>) = part.faces.into_iter().partition(flat);
    let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
    for f in wall {
        let from = vertices.len();
        vertices.extend(f.vertices);
        triangles.extend(f.triangles.into_iter().map(|t| t.map(|k| k + from)));
    }
    rest.push(face(0, vertices, triangles));
    for (id, f) in rest.iter_mut().enumerate() {
        f.id = id;
    }
    brep(rest)
}

fn places_of(part: &Brep) -> Vec<Place> {
    let mesh = Mesh::from_brep(part);
    places(&mesh, &Field::compute(&mesh, 2.0), 0.9)
}

/// A block `long` along Y with a gap `sand` wide in it, which is `deep` mm wider for `open` mm
/// in the middle. The wall on the other side is one face.
fn gap_with_opening(sand: f64, long: f64, open: f64, deep: f64) -> Brep {
    let (a, b) = ((long - open) / 2.0, (long + open) / 2.0);
    let (near, all) = (12.0 + sand, 24.0 + sand);
    let cuts = [
        ([12.0, 0.0, 10.0], [near, a, 40.0]),
        ([12.0, a, 10.0], [near + deep, b, 40.0]),
        ([12.0, b, 10.0], [near, long, 40.0]),
    ];
    one_wall(cut_box([all, long, 40.0], &cuts), 12.0)
}

#[test]
fn two_gaps_along_one_wall_are_two_places() {
    // The last two parts are long, so their samples are farther apart than the sand is thick.
    for (sand, long, open, deep) in [
        (6.0, 100.0, 40.0, 12.0),
        (6.0, 100.0, 12.0, 12.0),
        (2.0, 500.0, 40.0, 12.0),
        (2.0, 500.0, 3.0, 3.0),
    ] {
        let all = places_of(&gap_with_opening(sand, long, open, deep));
        let name = format!("{sand} mm, {open} open: {all:?}");
        assert_eq!(all.len(), 2, "{name}");
        let mut y: Vec<f64> = all.iter().map(|p| p.at[1]).collect();
        y.sort_by(f64::total_cmp);
        assert!(y[0] < (long - open) / 2.0, "{name}");
        assert!(y[1] > (long + open) / 2.0, "{name}");
        assert!(all.iter().all(|p| (p.sand - sand).abs() < 0.01), "{name}");
    }
}

#[test]
fn one_gap_is_one_place_however_its_walls_are_cut() {
    // Four pieces of wall on each side of a gap, also with samples far apart.
    for (sand, long) in [(6.0, 120.0), (2.0, 500.0)] {
        let cuts: Vec<(P, P)> = (0..4)
            .map(|k| {
                let y = |k: usize| long * k as f64 / 4.0;
                ([12.0, y(k), 10.0], [12.0 + sand, y(k + 1), 40.0])
            })
            .collect();
        let all = places_of(&cut_box([24.0 + sand, long, 40.0], &cuts));
        assert_eq!(all.len(), 1, "{sand} mm: {all:?}");
        assert_eq!(all[0].faces.len(), 8, "{sand} mm: {all:?}");
    }
    let all = places_of(&round_gap(15.0, 21.0, 33.0));
    assert_eq!(all.len(), 1, "a round gap: {all:?}");
}

/// Each straight stretch gets its own vent, although the sand goes on round the corner.
#[test]
fn a_gap_round_a_square_corner_is_one_place_for_each_stretch() {
    let slot = |x: [f64; 2], y: [f64; 2]| ([x[0], y[0], 10.0], [x[1], y[1], 40.0]);
    let l = [
        slot([20.0, 26.0], [20.0, 70.0]),
        slot([26.0, 70.0], [20.0, 26.0]),
    ];
    let all = places_of(&cut_box([90.0, 90.0, 40.0], &l));
    assert_eq!(all.len(), 2, "an L-shaped slot: {all:?}");
    // A post 38 x 38 in a pocket 50 x 50.
    let round = [
        slot([20.0, 70.0], [20.0, 26.0]),
        slot([20.0, 70.0], [64.0, 70.0]),
        slot([20.0, 26.0], [26.0, 64.0]),
        slot([64.0, 70.0], [26.0, 64.0]),
    ];
    let all = places_of(&cut_box([90.0, 90.0, 40.0], &round));
    assert_eq!(all.len(), 4, "a square post in a square pocket: {all:?}");
}

#[test]
fn a_thin_core_inside_the_part_is_thin_sand_too() {
    let core = ([0.0, 15.0, 17.0], [80.0, 65.0, 23.0]);
    let f = thin(&cut_box([80.0, 80.0, 40.0], &[core]));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].what.contains("is 6.0 mm thick"), "{}", f[0].what);
}

#[test]
fn wide_gaps_thin_ribs_holes_and_grooves_are_silent() {
    let block: P = [80.0, 80.0, 40.0];
    let parts = [
        ("a gap as wide as the ribs", ribs(2, 12.0, 12.0, 80.0)),
        ("a wide gap", ribs(2, 12.0, 30.0, 80.0)),
        ("thin ribs", ribs(5, 4.0, 8.0, 80.0)),
        ("a slit with no sand in it", ribs(2, 12.0, 0.8, 80.0)),
        ("one thick and one thin side", {
            cut_box(
                [46.0, 80.0, 40.0],
                &[([30.0, 0.0, 10.0], [38.0, 80.0, 40.0])],
            )
        }),
        ("a square hole", {
            cut_box(block, &[([36.0, 36.0, 0.0], [44.0, 44.0, 40.0])])
        }),
        ("a groove", {
            cut_box(block, &[([36.0, 0.0, 32.0], [44.0, 80.0, 40.0])])
        }),
        ("a wide round gap", round_gap(10.0, 26.0, 36.0)),
        ("a round hole", round_gap(1e-3, 6.0, 30.0)),
    ];
    for (name, part) in parts {
        let f = thin(&part);
        assert!(f.is_empty(), "{name}: {f:?}");
    }
}

#[test]
fn only_a_sand_mold_has_thin_sand() {
    for process in ["gravity-permanent", "gravity-plaster"] {
        let c = check(&ribs(2, 12.0, 6.0, 80.0), process);
        assert!(c.report.findings.iter().all(|f| f.rule_id != RULE));
    }
}

#[test]
fn the_stored_parts_have_no_thin_sand() {
    for name in ["clean", "cup", "boss", "hole", "rib", "thick", "strip"] {
        let path = common::data(&format!("parts/{name}.brep.json"));
        let f = thin(&reader::load(&path).expect("a stored part"));
        assert!(f.is_empty(), "{name}: {f:?}");
    }
}
