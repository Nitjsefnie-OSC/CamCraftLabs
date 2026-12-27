//! CAST-STEAM (CamCraftLabs#1406, part A, point 5): in a sand mold the sand between two faces of
//! the part gets too hot in the pour, and the steam it gives off can damage the casting; the
//! founder's practice is to push a vent where two faces face each other across sand thinner than
//! a limit of our own. The check names the narrowest such place of the part as a note, and says
//! nothing of a hole, which is drilled after casting.
//! Provenance: one founder's practice, read by the automatic subtitles of the videos the rule's
//! file names; our own geometry and our own limit (docs/decisions/1406-steam-and-relief.md).

use crate::catalog::{f1, faces_near, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::sample::Field;
use machinability::geom::{Mesh, V, add, dot, scale};

pub const RULE: &str = "CAST-STEAM";

/// The narrowest place where two faces of the part face each other across sand thinner than
/// `thin_mm`, as (the middle of the gap, the gap in mm, the two faces); None when there is none.
/// The faces of a hole are left out: such a hole is drilled after casting.
pub fn place(
    mesh: &Mesh,
    field: &Field,
    thin_mm: f64,
    hole_faces: &[usize],
) -> Option<(V, f64, Vec<usize>)> {
    let mut least: Option<(V, f64, Vec<usize>)> = None;
    for sm in &field.samples {
        if hole_faces.contains(&sm.face) {
            continue;
        }
        let o = add(sm.p, scale(sm.n, 1e-3));
        let Some((gap, tri)) = mesh.hit(o, sm.n) else {
            continue;
        };
        if gap >= thin_mm {
            continue;
        }
        let Some(back) = mesh.tris.get(tri) else {
            continue;
        };
        if hole_faces.contains(&back.face) || dot(back.n, sm.n) > -0.8 {
            continue;
        }
        if least.as_ref().is_none_or(|(_, g, _)| gap < *g - 1e-9) {
            least = Some((
                add(o, scale(sm.n, gap / 2.0)),
                gap,
                vec![sm.face, back.face],
            ));
        }
    }
    least
}

/// The note of the part, or nothing when no two faces face each other across thin sand.
pub fn check(
    rules: &Rules,
    mesh: &Mesh,
    field: &Field,
    hole_faces: &[usize],
) -> Result<Vec<Hit>, String> {
    let thin = rules.limit(RULE, "thin_sand_mm")?;
    let Some((at, gap, faces)) = place(mesh, field, thin, hole_faces) else {
        return Ok(Vec::new());
    };
    let what = tr!(
        "cast_steam.what",
        faces = face_list(&faces),
        gap = f1(gap),
        at = p3(at),
        limit = f1(thin)
    );
    Ok(vec![hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what,
            detail: faces_near(&faces, at),
            measure: None,
            extra: String::new(),
            first_fix: None,
            faces,
            at,
        },
    )])
}
