//! What the two samples of a wall step read: the walls measured squarely to the flat side, and whether
//! two steps are at the same part of the wall (reviews of CamCraftLabs#1098 and #1184,
//! CamCraftLabs#1352).
//! Provenance: our own geometry.

use crate::refine::Step;
use crate::sample::Field;
use std::collections::BTreeSet;

/// A ray meets the other side squarely when the cosine of the angle is within this of 1 (rounding).
const SQUARE: f64 = 1e-9;

/// Two steps are at the same part of the wall when their walls share more than this part of the smaller
/// of the two changes (our own choice, between two measures). The walls of the fluted cup taper, and
/// some samples of one step at two heights share less than 45 %. Of two steps one above the other, the
/// one ends where the other starts; on arms that differ they were seen to share 38 %.
const PART_SHARE: f64 = 0.4;

/// The faces with a sample whose ray meets a surface that is parallel to the face, from the face and
/// the `Field::facing` of each sample: no ramps.
pub(crate) fn level(samples: impl Iterator<Item = (usize, f64)>) -> BTreeSet<usize> {
    let level = samples.filter(|(_, facing)| *facing <= SQUARE - 1.0);
    level.map(|(face, _)| face).collect()
}

/// The part of the ray of sample `i` that is the wall there (CamCraftLabs#1098): all of it, but less on
/// a ramp over a flat face. The ray runs along the ramp's normal, so it is longer than the wall: two
/// samples of a 45 degree ramp show 1.4 times the change between them, which can be over the height of
/// the step. The distance from the flat face is the ray's times the cosine of the slope. A sample of
/// the flat face under a ramp reads the true wall, and a part whose walls all curve or taper has no
/// flat face to measure from.
fn square(field: &Field, i: usize) -> f64 {
    let slope = field.facing[i].abs();
    let on_level = field.ray[i].is_some_and(|(_, face)| field.level.contains(&face));
    if on_level && slope < 1.0 - SQUARE {
        slope
    } else {
        1.0
    }
}

/// The thinner and the thicker of the walls `rays`, measured at the two ends of `step` or of its copy,
/// squarely to the flat side.
pub(crate) fn squared(field: &Field, step: &Step, rays: [f64; 2]) -> [f64; 2] {
    let [a, b] = [(step.0, rays[0]), (step.1, rays[1])].map(|(i, ray)| ray * square(field, i));
    [a.min(b), a.max(b)]
}

/// The thinner and the thicker wall of a step where it was found (`squared`).
pub(crate) fn walls_of(field: &Field, step: &Step) -> [f64; 2] {
    let rays = [step.0, step.1].map(|i| field.wall(i).unwrap_or(0.0));
    squared(field, step, rays)
}

/// The change of the wall over a step (`squared`).
pub(crate) fn change_of(field: &Field, step: &Step) -> f64 {
    let [thin, thick] = walls_of(field, step);
    thick - thin
}

/// How far apart the two samples of a step are: along the flat side when one is on a ramp over it.
pub(crate) fn apart(field: &Field, step: &Step) -> f64 {
    if square(field, step.0).min(square(field, step.1)) < 1.0 {
        let along = step.3.powi(2) - change_of(field, step).powi(2);
        along.max(0.0).sqrt()
    } else {
        step.3
    }
}

/// True for two steps, each as its thinner and its thicker wall, at the same part of the wall. Two
/// steps one above the other on the same arms are not.
pub(crate) fn same_part([lo, hi]: [f64; 2], [thin, thick]: [f64; 2]) -> bool {
    hi.min(thick) - lo.max(thin) > (hi - lo).min(thick - thin) * PART_SHARE
}
