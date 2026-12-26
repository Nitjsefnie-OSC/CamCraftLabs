//! What the two samples of a wall step read: the walls measured squarely to the flat side, and whether
//! two steps are at the same part of the wall (reviews of CamCraftLabs#1098 and #1184,
//! CamCraftLabs#1352).
//! Provenance: our own geometry.

use crate::refine::Step;
use crate::sample::Field;
use machinability::geom::{V, dot};
use std::collections::BTreeSet;

/// The normals of one flat face differ by no more than this in their dot product (rounding only).
const FLAT: f64 = 1e-9;

/// Two steps are at the same part of the wall when their walls share more than this part of the smaller
/// of the two changes (our own choice, between two measures). The walls of the fluted cup taper, and
/// some samples of one step at two heights share less than 45 %. Of two steps one above the other, the
/// one ends where the other starts; on arms that differ they were seen to share 38 %.
const PART_SHARE: f64 = 0.4;

/// The faces with a sample whose ray meets a surface that is parallel to the face, for the faces and
/// the `facing` of the samples: no ramps.
pub(crate) fn level(samples: impl Iterator<Item = (usize, f64)>) -> BTreeSet<usize> {
    let level = samples.filter(|(_, facing)| *facing <= FLAT - 1.0);
    level.map(|(face, _)| face).collect()
}

/// The part of the two measured walls of a step that counts (CamCraftLabs#1098): all of them, but less
/// for two samples of one flat ramp over a flat face. Their rays run along the ramp's normal, so both
/// are longer than the wall there: on a 45 degree ramp they show 1.4 times the change between them,
/// which can be over the height of the step. The distance from the flat face is the ray's times the
/// cosine of the slope. Two samples of the flat face under a ramp land on the ramp and read the true
/// wall, and a part whose walls all curve or taper has no flat face to measure from.
pub(crate) fn square(field: &Field, step: &Step) -> f64 {
    let (i, j) = (step.0, step.1);
    let one = |a: V, b: V| dot(a, b) >= 1.0 - FLAT;
    let flat = one(field.samples[i].n, field.samples[j].n) && one(field.back[i], field.back[j]);
    let on_level = |k: usize| field.ray[k].is_some_and(|(_, face)| field.level.contains(&face));
    let slope = field.facing[i].abs();
    if flat && slope < 1.0 - FLAT && on_level(i) && on_level(j) {
        slope
    } else {
        1.0
    }
}

/// The thinner and the thicker wall of a step as its rays measured them.
pub(crate) fn rays_of(field: &Field, step: &Step) -> [f64; 2] {
    let [a, b] = [step.0, step.1].map(|i| field.wall(i).unwrap_or(0.0));
    [a.min(b), a.max(b)]
}

/// The thinner and the thicker wall of a step where it was found (`square`).
pub(crate) fn walls_of(field: &Field, step: &Step) -> [f64; 2] {
    let part = square(field, step);
    rays_of(field, step).map(|w| w * part)
}

/// The change of the wall over a step (`square`).
pub(crate) fn change_of(field: &Field, step: &Step) -> f64 {
    step.2 * square(field, step)
}

/// True for two steps, each as its thinner and its thicker wall, at the same part of the wall. Two
/// steps one above the other on the same arms are not.
pub(crate) fn same_part([lo, hi]: [f64; 2], [thin, thick]: [f64; 2]) -> bool {
    hi.min(thick) - lo.max(thin) > (hi - lo).min(thick - thin) * PART_SHARE
}
