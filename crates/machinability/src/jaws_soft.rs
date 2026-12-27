//! Where the soft jaws sit (CamCraftLabs#1294): on the two opposite sides of the outline that the
//! setup leaves, for a part with no pair of parallel faces. **Show jaws** draws them from here, and
//! the ways to hold name them only when they can be placed here. The frame is the one of `jaws_fit`.
//! Provenance: our own geometry on the plan's faces and the outline.

use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, cross, dot, scale, sub, unit};
use crate::jaws::{JawType, Jaws, Refusal, Sizes};
use crate::jaws_fit::{lowest, stretch};
use crate::jaws_geo::{Frame, Solid, TOUCH};
use crate::outline::{Closing, Outline, outline};
use crate::pair;
use crate::plan::Setup;
use crate::settings::Settings;
use crate::sizes::{face_reach, reach};
use crate::soft_body;
use crate::soft_contact;
use crate::soft_places::SAME;
use crate::soft_tips;

/// Another direction is only tried within 10 degrees of the first one (the cosine). Our own number.
const BESIDE: f64 = 0.985;

/// The soft jaws (CamCraftLabs#1294): two blocks that close on the two opposite sides of the
/// outline at the outermost points of the part, for a part with no pair of parallel faces left.
/// What is drawn are blanks that the shop still has to mill to the part's own shape: they stand
/// outside the outermost points of the two sides, so the part never enters them (`jaws_script`
/// draws them as a plain pair).
pub(crate) fn soft_jaws(
    brep: &Brep,
    (setup, later): (&Setup, &[usize]),
    s: &Settings,
    sizes: &Sizes,
) -> Result<Jaws, Refusal> {
    let mesh = Mesh::from_brep(brep);
    let d = setup.direction;
    let (cut, later) = (&setup.faces[..], later);
    let shape = outline(brep, &mesh, d, (cut, later), s.min_grip);
    // As the advice does (holdgeo::facts): when the closest pair gave way, the opening is the held
    // pair's, and no soft jaws are offered on the boss; the drawing refuses the same.
    let taken: Vec<usize> = [cut, later].concat();
    let held = pair::narrowest_pair(brep, d, (cut, later), s.min_grip, s.vise_width);
    let low = pair::too_low(brep, d, cut, s.min_grip);
    if !low && pair::gave_way(brep, d, &taken, s.min_grip, held.as_ref()) {
        return Err(Refusal::NoOutline);
    }
    on_sides(brep, &mesh, setup, &shape, s, sizes).map(|(jaws, _)| jaws)
}

/// The soft jaws on the two sides that `shape` names: the outline of the part in `setup`. The ways to
/// hold ask here with the outline that they have, so they name no soft jaws that the drawing refuses.
/// The second value is how far the jaws open.
pub(crate) fn on_sides(
    brep: &Brep,
    mesh: &Mesh,
    setup: &Setup,
    shape: &Outline,
    s: &Settings,
    sizes: &Sizes,
) -> Result<(Jaws, f64), Refusal> {
    let (Some(w), Some(c)) = (shape.jaws, shape.jaws_dir) else {
        return Err(Refusal::NoOutline);
    };
    if w > s.vise_width + 1e-6 {
        let vise = s.vise_width;
        return Err(Refusal::Wide { gap: w, vise });
    }
    let close = |dir: V, faces: &[usize]| closing(brep, mesh, setup, (dir, faces), s, sizes);
    let refused = match close(c, &shape.jaws_faces) {
        Ok(jaws) => return Ok((jaws, w)),
        Err(e @ Refusal::Apart { .. }) => e,
        // The part would bend, or its sides are too low: no other direction is an answer to that.
        Err(e) => return Err(e),
    };
    // The first direction is square to what the jaws face, so on a round with slots it can lie a
    // little beside the one in which each jaw rests on the two corners of a slot. The outline asks
    // for the smallest opening, so only a direction that opens no farther is a better answer.
    let others = shape.others(brep, setup.direction, s.min_grip);
    let beside = |o: &&Closing| o.open <= w + TOUCH && dot(o.dir, c).abs() >= BESIDE;
    let mut held = others.iter().filter(beside).filter_map(|o| {
        let jaws = close(o.dir, &o.faces).ok()?;
        Some((jaws, o.open))
    });
    held.next().ok_or(refused)
}

/// The soft jaws that close along `c` on the faces `pressed`.
fn closing(
    brep: &Brep,
    mesh: &Mesh,
    setup: &Setup,
    (c, pressed): (V, &[usize]),
    s: &Settings,
    sizes: &Sizes,
) -> Result<Jaws, Refusal> {
    // The outline gives the closing direction square to the tool already; this takes out rounding.
    let z = unit(setup.direction);
    let y = unit(sub(c, scale(z, dot(c, z))));
    let x = unit(cross(y, z));
    let plus = reach(brep, y).unwrap_or_default();
    let minus = reach(brep, scale(y, -1.0)).unwrap_or_default();
    let gap = plus + minus;
    // Each jaw presses on the faces of its side that reach its plane, not on those that lie behind
    // it. The grip is what both jaws touch at the same places along them (`soft_contact`).
    let touched = |a: V, far: f64| -> Vec<&Face> {
        let listed = brep.faces.iter();
        listed
            .filter(|f| pressed.contains(&f.id))
            .filter(|f| face_reach(f, a).is_some_and(|t| t > far - TOUCH))
            .collect()
    };
    let (one, other) = (touched(y, plus), touched(scale(y, -1.0), minus));
    let ([a0, a1], [b0, b1]) = (stretch(&one, x), stretch(&other, x));
    let across = [a0.max(b0), a1.min(b1)];
    let jaws = soft_contact::Reach {
        ceiling: lowest(brep, z) + sizes.jaw_h,
        wide: sizes.jaw_w,
        min: s.min_grip,
    };
    let opposite = if across[1] - across[0] < s.min_grip - TOUCH {
        Err(0.0)
    } else {
        soft_contact::shared(&one, &other, [x, y, z], &jaws)
    };
    let refusal = |grip| {
        let min = s.min_grip;
        if grip > SAME {
            Refusal::LowGrip { grip, min }
        } else {
            Refusal::Apart { min }
        }
    };
    let held = match opposite {
        // Where nothing lies opposite, one tip can still press half way between two (a gear with an
        // odd number of teeth), when the part is solid between the three.
        Err(grip) if grip <= SAME => {
            let three = soft_tips::between(&one, &other, [x, y, z], &jaws);
            let (held, three) = three.map_err(refusal)?;
            let band = [held.top - held.height, held.top];
            if !soft_body::solid(mesh, [x, y, z], (plus, gap), band, &three) {
                return Err(Refusal::Bends);
            }
            held
        }
        opposite => opposite.map_err(refusal)?,
    };
    // The top of the jaws is level with the top of what they hold, as in `level`.
    let bottom = held.top - sizes.jaw_h;
    let mut faces: Vec<usize> = one.iter().chain(&other).map(|f| f.id).collect();
    faces.sort_unstable();
    faces.dedup();
    let hw = sizes.jaw_w / 2.0;
    let t = sizes.jaw_t;
    let fixed = Solid::blank([-hw, 0.0, 0.0], [hw, t, sizes.jaw_h]);
    let movable = Solid::blank([-hw, -gap - t, 0.0], [hw, -gap, sizes.jaw_h]);
    let origin = add(add(scale(x, held.middle), scale(y, plus)), scale(z, bottom));
    Ok(Jaws {
        kind: JawType::Soft,
        frame: Frame { origin, x, y, z },
        fixed,
        movable,
        side: setup.side.clone(),
        faces,
        grip_height: held.height,
        grip_length: held.length,
    })
}
