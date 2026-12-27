//! MOLD-WALL-VAR (CamCraftLabs#1322): a low rim on one face of a plate is a lip on the plate, not
//! a wall of the part: neither the width across the rim, nor the height of the rim with the plate,
//! is a wall measure -- the plate under it is the wall. A rim that goes on through the plate as one
//! wall, as the rim of a wheel and the uneven rims of CamCraftLabs#1194 and #1213 do, is no such
//! lip and keeps its measures.
//! Provenance: our own geometry; the shares are our own choices.

use super::rises::{Side, past_a_plate, way_across};
use super::taper::Pairs;
use super::{Part, SAME_LENGTH};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};

/// The ways of the fan that looks for the top of the band, every 22.5 degrees of a full turn (our
/// own choice). The way up to the top of the rim is not the way down to the bottom of the plate: a
/// half turn makes the result depend on how the part lies (review of CamCraftLabs#1405).
const FAN: usize = 16;

/// The face met at the top of a band is met within about 41 degrees of the way: its outward
/// normal points along the way by at least this share (our own choice, between the 45 and the
/// 22.5 degrees of the fan). A face met more slant is the side of the part, not the top of a
/// band over a plate (CamCraftLabs#1322).
const SQUARE: f64 = 0.75;

/// The share of the measure the top of the band is at least as wide across it (our own choice):
/// the rim of CamCraftLabs#1322 slopes to a tip 0.8 times as wide as its foot, so its top is at
/// least 0.8 of the measure across it; the wall of a slot or notch cut into the bottom of the part
/// is much less -- half the measure under the thick base of a channel (CamCraftLabs#1365).
const BAND: f64 = 2.0 / 3.0;

/// A side of a low rim leans in by more than this share of the height it covers, below the middle
/// of the rim and above it too (our own choice). The rims of CamCraftLabs#1322 lean in by 0.67 or
/// more there. What a molded thick end has does not: 5 degrees of draft are 0.09, and a fillet at the
/// foot of its step or a round at its top, as large as the step is high, leans in by no more than
/// 0.47 on one side of the middle. A band without such a side is the thick end of a plate or a
/// rib, and keeps its measures (CamCraftLabs#1063, reviews of CamCraftLabs#1405).
const LEAN: f64 = 0.6;

/// The heights of a rim, as shares of it, between which the lean of its sides is measured (our own
/// choice): away from its foot and its top, where a fillet or a round is.
const LEVELS: [f64; 3] = [0.35, 0.5, 0.65];

/// The skin on top of the rim when the wall measure at sample `i` (thickness `t`) is the width of a
/// low rim on one face of a plate (CamCraftLabs#1322): the measure is thicker than the nominal wall
/// (the plate), the rim it is across does not go on through the plate as one wall, seen from either of the two
/// skins, and the measure is across a band of material that ends near by and is lower than it is
/// wide. The height of the rim with the plate is no wall measure either, for the same reason
/// (`is_rim_height`).
pub(super) fn plate_rim_top(p: &Part, i: usize, t: f64, pairs: &Pairs) -> Option<usize> {
    // The plate itself is as thick as the nominal wall; a rim narrower than the plate is no wider
    // band than the plate it stands on.
    if t <= p.nominal + SAME_LENGTH {
        return None;
    }
    let f = p.field;
    let g = pairs.far[i]?;
    let s = &f.samples[i];
    let a = (pairs.own[i], s.p, s.n);
    let b = (g, sub(s.p, scale(s.n, t)), f.back[i]);
    // The rim of a wheel and the uneven rims of CamCraftLabs#1194 and #1213 go on through the
    // plate as one wall: seen from either of the two skins, such a measure is no lip.
    if [(a, b), (b, a)]
        .iter()
        .any(|&(x, y)| goes_on(p, x, y, pairs))
    {
        return None;
    }
    across_rim(p, t, a, b, pairs)
}

/// True when the region is the height of a low rim on one face of the plate with the plate
/// (CamCraftLabs#1322): every measure of it is thicker than the nominal wall, it stands on a
/// column whose top is narrower than the measure and wider than the rim is high, and the part has
/// a rim of that width left out as a lip on the plate whose top is a skin of the measure
/// (`Pairs::rim_widths`): a rim at one end of a plate says nothing about a thick end at the other.
/// The plate under the rim is the wall, not the rim with it. The short thick end of a plate and the height of a wheel
/// have no such width left out, and keep their measures.
pub(super) fn is_rim_height(p: &Part, region: &[(usize, f64)], pairs: &Pairs) -> bool {
    !region.is_empty()
        && region.iter().all(|&(i, t)| {
            t > p.nominal + SAME_LENGTH
                && column_at(p, i, t, pairs)
                && pairs.rim_widths.iter().any(|&(top, w)| {
                    t < p.nominal + w - SAME_LENGTH
                        && (top == pairs.own[i] || Some(top) == pairs.far[i])
                })
        })
}

/// True when some skin of the measure at sample `i` is the top of a column: a width of it less
/// than the measure is thick, and more than the measure is thicker than the nominal wall, so the
/// column stands under that width on the plate. The width is the least chord of the skin through
/// the sample, or one of the two ways across the band of the skin -- along its nearest edge and
/// square to it -- where the least chord is cut short by the end of the part near the sample: the
/// top of a rim along a long part ends with the part, and its width across the band is the width
/// of the column (CamCraftLabs#1322).
fn column_at(p: &Part, i: usize, t: f64, pairs: &Pairs) -> bool {
    let f = p.field;
    let Some(g) = pairs.far[i] else {
        return false;
    };
    let s = &f.samples[i];
    let a = (pairs.own[i], s.p, s.n);
    let b = (g, sub(s.p, scale(s.n, t)), f.back[i]);
    let on_the_column = |w: f64| w < t - SAME_LENGTH && t - p.nominal < w + SAME_LENGTH;
    [a, b].into_iter().any(|side| {
        pairs
            .skins
            .width(p.mesh, side.0, side.1, side.2)
            .is_some_and(|(w, _, _)| on_the_column(w))
            || pairs
                .skins
                .across_widths(p.mesh, side.0, (side.1, side.2))
                .is_some_and(|ws| ws.iter().any(|&(w, _, _)| on_the_column(w)))
    })
}

/// True when the rim of the measure goes on through the plate as one wall: the way across the
/// skin `x` meets a plate past which the same wall or a short half goes on (`past_a_plate`).
fn goes_on(p: &Part, x: Side, y: Side, pairs: &Pairs) -> bool {
    way_across(p, &pairs.skins, x, y.0).is_some_and(|d| {
        [d, scale(d, -1.0)]
            .into_iter()
            .any(|on| past_a_plate(p, x, y, on).is_some())
    })
}

/// The skin on top of the rim when the measure is across a low rim: from its middle, some way square
/// to the measure finds the part ending near by (the band is narrow), the face met there is the top
/// of the band, nearly as wide as the measure across it and not wider, the way down from the
/// middle to the end of the part is at least the nominal wall (the measure is up on the plate, not
/// in it), the rim is lower than it is wide, and a side of it leans in (`leans_in`).
fn across_rim(p: &Part, t: f64, x: Side, y: Side, pairs: &Pairs) -> Option<usize> {
    let m = middle_of(x.1, y.1);
    let d = unit(sub(y.1, x.1));
    ways(d).find_map(|way| band_top(p, t, m, d, way, pairs))
}

/// The skin met on the way `way` from the middle `m` of the measure when it is the top of a low band
/// on the plate: the part ends near by square to the measure, the face met there is the narrow top
/// of the band, the way down is at least the nominal wall, the band is lower than it is wide, and a
/// side of it leans in.
fn band_top(p: &Part, t: f64, m: V, d: V, way: V, pairs: &Pairs) -> Option<usize> {
    // The part ends near by square to the measure: a band, not a body.
    let (e_up, tri) = p.mesh.hit(add(m, scale(way, 1e-6)), way)?;
    if e_up >= t - SAME_LENGTH {
        return None;
    }
    let tri = p.mesh.tris.get(tri)?;
    // The face met at the top of the band is met nearly square to the way: a face met at a slant
    // is the side of the part, not the top of a band over a plate. From the middle of the height
    // of a thick end of a plate a way at 45 degrees to its side meets the side at 0.71 of square
    // and would pass for the top of a band (CamCraftLabs#1322).
    if dot(tri.n, way) < SQUARE {
        return None;
    }
    let face = pairs.skins.of(tri.face);
    let (lo, hi) = pairs
        .skins
        .chord(p.mesh, face, add(m, scale(way, e_up)), d)?;
    // The top of the band is not wider than the measure: from a measure at the tip of the rim it is
    // as wide (CamCraftLabs#1322).
    if hi - lo > t + SAME_LENGTH {
        return None;
    }
    // The top of the band is nearly as wide as the measure across it: the measure is across the
    // band, and the top of the band closes it. A face whose extent along the measure is much less
    // than the measure -- the wall of a slot or notch cut into the bottom of the part, as under the
    // thick base of a channel (CamCraftLabs#1365) -- is a notch beside the measure, not the top of
    // the band the measure crosses (CamCraftLabs#1322).
    if hi - lo < BAND * t {
        return None;
    }
    // The way down from the middle, the opposite of the way up: at least the nominal wall of
    // material lies below it, so the measure is up on the plate. The face met on the way down is
    // met nearly square too: a side face met at a slant is no bottom of the part, and the way
    // down across a solid part measures a slant, not the material below the measure
    // (CamCraftLabs#1322).
    let (e_down, tri_down) = p
        .mesh
        .hit(add(m, scale(scale(way, -1.0), 1e-6)), scale(way, -1.0))?;
    let tri_down = p.mesh.tris.get(tri_down)?;
    if dot(tri_down.n, scale(way, -1.0)) < SQUARE {
        return None;
    }
    if e_down < p.nominal - SAME_LENGTH {
        return None;
    }
    // The rim is lower than it is wide: the whole height of the band, from the bottom of the part
    // to the top of the band, is less than the nominal wall and the width together.
    if e_up + e_down >= p.nominal + t - SAME_LENGTH {
        return None;
    }
    // Heights are square to the bottom of the plate, also along a slant way. The middle of the top
    // of the band has the band under it.
    let up = scale(tri_down.n, -1.0);
    let square = dot(up, way);
    let on_plate = add(
        add(m, scale(d, (lo + hi) / 2.0)),
        scale(up, p.nominal - e_down * square),
    );
    let height = (e_up + e_down) * square - p.nominal;
    leans_in(p, on_plate, scale(up, height), d).then_some(face)
}

/// True when a side of the band over `foot`, `up` high, leans in on the way `d` or the other way: by
/// more than [`LEAN`] both below and above the middle of the height. The width of the band at its
/// foot and at its top does not say this: a fillet widens the one and a round narrows the other.
fn leans_in(p: &Part, foot: V, up: V, d: V) -> bool {
    let high = len(up);
    [d, scale(d, -1.0)].into_iter().any(|way| {
        let [low, middle, top] = LEVELS.map(|share| {
            let at = add(foot, scale(up, share));
            p.mesh.hit(at, way).map(|(side, _)| side)
        });
        let leans = |from: Option<f64>, to: Option<f64>, share: f64| {
            from.zip(to)
                .is_some_and(|(a, b)| a - b > LEAN * share * high)
        };
        leans(low, middle, LEVELS[1] - LEVELS[0]) && leans(middle, top, LEVELS[2] - LEVELS[1])
    })
}

/// The ways square to `d`, every 22.5 degrees of a full turn.
fn ways(d: V) -> impl Iterator<Item = V> {
    let a = if d[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(d, a));
    let v = unit(cross(d, u));
    (0..FAN).map(move |k| {
        let angle = (k as f64) * std::f64::consts::TAU / FAN as f64;
        add(scale(u, angle.cos()), scale(v, angle.sin()))
    })
}

fn middle_of(a: V, b: V) -> V {
    scale(add(a, b), 0.5)
}
