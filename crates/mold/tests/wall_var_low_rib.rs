//! MOLD-WALL-VAR (CamCraftLabs#1436): a low rib with upright sides is no wall, as a low rim with
//! sloped sides is none, and a turned thick end with a large chamfer at the foot of its step keeps
//! its finding, as the same end drawn straight does.
//! Provenance: our own test geometry.
mod turned_parts;

use machinability::brep::Brep;
use machinability::geom::{V, dot};
use mold::Settings;
use turned_parts::{prism, turned};

const Z: V = [0.0, 0.0, 1.0];
const X: V = [1.0, 0.0, 0.0];

/// The MOLD-WALL-VAR findings of a part as their measured texts.
fn findings(part: &Brep, pull: V) -> Vec<String> {
    let s = Settings {
        material: "pp".into(),
        spacing: 1.0,
        pull,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    let all = c.report.findings.iter();
    all.filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

/// The findings of an outline straight and turned, each pulled along z and x.
fn all_findings(outline: &[[f64; 2]]) -> Vec<(String, Vec<String>)> {
    [
        ("straight", 0, Z),
        ("straight", 0, X),
        ("48 steps", 48, X),
        ("96 steps", 96, Z),
    ]
    .into_iter()
    .map(|(how, steps, pull)| {
        let part = if steps == 0 {
            prism(outline, 20.0)
        } else {
            turned(outline, steps)
        };
        (format!("{how}, pull {pull:?}"), findings(&part, pull))
    })
    .collect()
}

/// A plate `t` thick and 40 mm long with a rib on it that is `wide` at its foot and `up` high, whose
/// sides lean in by `lean` mm each. The plate goes on for `past` mm behind the rib.
fn rib(t: f64, (wide, up): (f64, f64), lean: f64, past: f64) -> Vec<[f64; 2]> {
    let (a, b) = (44.0 - past - wide, 44.0 - past);
    let mut out = vec![[4.0, 0.0], [44.0, 0.0]];
    if past > 0.0 {
        out.extend([[44.0, t], [b, t]]);
    }
    out.extend([[b - lean, t + up], [a + lean, t + up], [a, t], [4.0, t]]);
    out
}

/// The rib of the issue, 2.55 mm wide and 1.02 mm high on a plate of 1.5 mm, gave 1.50 to 2.52 mm.
/// Others: with 2 degrees of draft, lower, and nearly as high as it is wide.
#[test]
fn a_low_rib_gives_no_finding() {
    std::thread::scope(|s| {
        for (t, size, lean) in [
            (1.5, (2.55, 1.02), 0.0),
            (1.5, (2.25, 1.69), 0.059),
            (2.0, (3.4, 0.68), 0.0),
            (2.5, (3.75, 1.88), 0.0),
        ] {
            s.spawn(move || {
                for (how, found) in all_findings(&rib(t, size, lean, 18.0)) {
                    assert!(found.is_empty(), "{t} {size:?} {lean}, {how}: {found:?}");
                }
            });
        }
    });
}

/// The plate goes on behind the rib by just its own thickness: that is enough, and a rounding error
/// does not decide it.
#[test]
fn a_low_rib_near_the_end_of_the_plate_gives_no_finding() {
    for (t, size) in [(2.0, (2.85, 1.0)), (2.0, (3.0, 1.5)), (1.5, (2.5, 1.0))] {
        for (how, found) in all_findings(&rib(t, size, 0.0, t)) {
            assert!(found.is_empty(), "{t} {size:?}, {how}: {found:?}");
        }
    }
}

/// A rib higher than it is wide, a band wider than twice the plate is thick, and the same band at the
/// end of the plate or 0.3 mm before it keep their finding.
#[test]
fn a_tall_rib_a_wide_band_and_a_thick_end_keep_their_finding() {
    std::thread::scope(|s| {
        for (t, size, past, want) in [
            (2.0, (3.4, 4.08), 18.0, "2.00 to 3.40 mm"),
            (1.5, (6.0, 1.2), 18.0, "1.50 to 2.70 mm"),
            (2.0, (2.85, 1.0), 0.0, "2.00 to 3.00 mm"),
            (2.0, (2.85, 1.0), 0.3, "2.00 to 3.00 mm"),
        ] {
            s.spawn(move || {
                let part = turned(&rib(t, size, 0.0, past), 96);
                for pull in [Z, X] {
                    let found = findings(&part, pull);
                    assert_eq!(found.len(), 1, "{t} {size:?} {past}: {found:?}");
                    assert!(found[0].contains(want), "{t} {size:?} {past}: {found:?}");
                }
            });
        }
    });
}

/// A strip of the round outer face of a thick end is no rib, though the part has a lower face on both
/// sides of it: the width of the end keeps its finding.
#[test]
fn a_strip_of_a_round_face_is_no_rib() {
    let end = [
        [4.0, 0.0],
        [44.0, 0.0],
        [44.0, 5.0],
        [40.2, 5.0],
        [39.5, 4.0],
        [39.5, 3.0],
        [4.0, 3.0],
    ];
    let found = findings(&turned(&end, 96), X);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("3.00 to 4.50 mm"), "{found:?}");
}

/// The part and its pull along x, turned by `about_x` and then `about_z` degrees.
fn posed(part: &Brep, about_x: f64, about_z: f64) -> (Brep, V) {
    let (sx, cx) = about_x.to_radians().sin_cos();
    let (sz, cz) = about_z.to_radians().sin_cos();
    let rows = [
        [cz, -sz, 0.0],
        [cx * sz, cx * cz, -sx],
        [sx * sz, sx * cz, cx],
    ];
    let turn = |v: V| rows.map(|r| dot(r, v));
    let mut part = part.clone();
    for f in &mut part.faces {
        f.normal = turn(f.normal);
        f.vertices.iter_mut().for_each(|p| *p = turn(*p));
    }
    (part, turn(X))
}

/// How the part lies does not change the answer.
#[test]
fn a_low_rib_gives_no_finding_in_any_pose() {
    let parts = [
        prism(&rib(1.5, (2.55, 1.02), 0.0, 18.0), 20.0),
        prism(&rib(2.0, (3.4, 1.7), 0.03, 18.0), 20.0),
        turned(&rib(1.5, (2.55, 1.02), 0.0, 18.0), 48),
    ];
    std::thread::scope(|s| {
        for (k, part) in parts.iter().enumerate() {
            s.spawn(move || {
                for about_x in [0.0, 17.0, 90.0, 197.0] {
                    for about_z in [0.0, 23.0, 45.0] {
                        let (part, pull) = posed(part, about_x, about_z);
                        let found = findings(&part, pull);
                        assert!(found.is_empty(), "{k}, {about_x} {about_z}: {found:?}");
                    }
                }
            });
        }
    });
}

/// The outline of the issue, a chamfer of 0.9 mm at the foot of a step of 1.5 mm, gave nothing when
/// it was turned, and 2.00 to 3.50 mm when it was straight. It is 0.6 of the step, the smallest share
/// that lost its finding. Others: 0.9 of the step, and 0.7 with slopes of 35 and 54 degrees.
#[test]
fn a_thick_end_with_a_large_chamfer_keeps_its_finding() {
    std::thread::scope(|s| {
        for (high, lean) in [(0.9, 0.9), (1.35, 1.35), (1.05, 0.735), (1.05, 1.365)] {
            s.spawn(move || {
                let end = [
                    [4.0, 0.0],
                    [44.0, 0.0],
                    [44.0, 3.5],
                    [41.0, 3.5],
                    [41.0, 2.0 + high],
                    [41.0 - lean, 2.0],
                    [4.0, 2.0],
                ];
                for (how, found) in all_findings(&end) {
                    assert_eq!(found.len(), 1, "{high} {lean}, {how}: {found:?}");
                    assert!(
                        found[0].contains("2.00 to 3.50 mm"),
                        "{high} {lean}, {how}: {found:?}"
                    );
                }
            });
        }
    });
}
