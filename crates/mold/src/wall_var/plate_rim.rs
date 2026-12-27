//! MOLD-WALL-VAR (CamCraftLabs#1322): a low rim on one face of a plate is a lip on the plate, not
//! a wall of the part: neither the width across the rim, nor the height of the rim with the plate,
//! is a wall measure -- the plate under it is the wall. A rim that goes on through the plate as one
//! wall, as the rim of a wheel and the uneven rims of CamCraftLabs#1194 and #1213 do, is no such
//! lip and keeps its measures.
//! Provenance: our own geometry; the shares are our own choices.

use super::rises::{Side, past_a_plate, way_across};
use super::taper::Pairs;
use super::{LIKE_MOST, Part, SAME_LENGTH};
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
/// 0.47 on one side of the middle. A band without such a side is the thick end of a plate and keeps
/// its measures (CamCraftLabs#1063, reviews of CamCraftLabs#1405), but not when it is a rib (`is_rib`).
const LEAN: f64 = 0.6;

/// The heights of a rim, as shares of it, between which the lean of its sides is measured (our own
/// choice): away from its foot and its top, where a fillet or a round is.
const LEVELS: [f64; 3] = [0.35, 0.5, 0.65];

/// The same for the foot of a rim (our own choice). A low rim stands on the plate and leans in
/// higher up. A side that leans in here too, below and above the middle of these, comes up from the
/// plate as a chamfer at the step of a thick end does (CamCraftLabs#1436). A fillet does not: it is
/// steep in the upper part.
const FOOT: [f64; 3] = [0.05, 0.2, 0.35];

/// The plate goes on past a side of a rib when it is still there this many nominal walls, or heights
/// of the rib if that is more, from the side (our own choice): a shorter piece is a ledge at the end
/// of the plate (CamCraftLabs#1436). A little less than one, so that a plate that goes on for just one
/// passes on the mesh of a round edge too, which lies inside the edge.
const PAST: f64 = 0.9;

/// A rib is at most this many times as wide as the nominal wall (our own choice, over the 1.7 of the
/// widest rim of CamCraftLabs#1322): a wider band is a thicker part of the plate, and its thickness
/// is a wall.
const RIB: f64 = 2.0;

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
/// in it), the rim is lower than it is wide, and a side of it leans in (`leans_in`) or the plate goes
/// on past both sides (`is_rib`).
fn across_rim(p: &Part, t: f64, x: Side, y: Side, pairs: &Pairs) -> Option<usize> {
    let m = middle_of(x.1, y.1);
    let d = unit(sub(y.1, x.1));
    ways(d).find_map(|way| band_top(p, t, m, d, way, pairs))
}

/// The skin met on the way `way` from the middle `m` of the measure when it is the top of a low band
/// on the plate: the part ends near by square to the measure, the face met there is the narrow top
/// of the band, the way down is at least the nominal wall, the band is lower than it is wide, and a
/// side of it leans in or it is a rib.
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
    // A measure between two sides with draft slants against the top: its chord runs along the top
    // (CamCraftLabs#1436).
    let d = unit(sub(d, scale(tri.n, dot(d, tri.n))));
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
    let rise = scale(up, height);
    (leans_in(p, on_plate, rise, d) || is_rib(p, on_plate, rise, (d, t))).then_some(face)
}

/// True when a side of the band over `foot`, `up` high, leans in on the way `d` or the other way in
/// the middle of its height ([`LEVELS`]), and does not do so from the plate up ([`FOOT`]). The width
/// of the band at its foot and at its top does not say this: a fillet widens the one and a round
/// narrows the other.
fn leans_in(p: &Part, foot: V, up: V, d: V) -> bool {
    [d, scale(d, -1.0)]
        .into_iter()
        .any(|way| leans(p, foot, up, way, LEVELS) && !leans(p, foot, up, way, FOOT))
}

/// True when the side of the band on the `way` leans in by more than [`LEAN`] between the first two
/// of the `levels` and between the last two.
fn leans(p: &Part, foot: V, up: V, way: V, levels: [f64; 3]) -> bool {
    let [low, middle, top] = levels.map(|share| side_at(p, foot, up, way, share));
    let more = |from: Option<f64>, to: Option<f64>, share: f64| {
        from.zip(to)
            .is_some_and(|(a, b)| a - b > LEAN * share * len(up))
    };
    more(low, middle, levels[1] - levels[0]) && more(middle, top, levels[2] - levels[1])
}

/// How far the side of the band is on the `way`, at the `share` of its height.
fn side_at(p: &Part, foot: V, up: V, way: V, share: f64) -> Option<f64> {
    let at = add(foot, scale(up, share));
    p.mesh.hit(at, way).map(|(side, _)| side)
}

/// True when the wall measure at sample `i` (thickness `t`) is the height of a low rib with the plate
/// it stands on (CamCraftLabs#1436): one of its two skins is the top of a band lower than it is wide,
/// and the plate goes on past both sides of it. The thick end of a plate is no such band, so this
/// needs no width left out elsewhere, as the height of a rim does (`is_rim_height`).
pub(super) fn is_rib_height(p: &Part, i: usize, t: f64, pairs: &Pairs) -> bool {
    let high = t - p.nominal;
    let Some(far) = pairs.far[i].filter(|_| high > SAME_LENGTH) else {
        return false;
    };
    let s = &p.field.samples[i];
    let across = sub(s.p, scale(s.n, t));
    let skins = [(pairs.own[i], s.p, s.n), (far, across, p.field.back[i])];
    skins.into_iter().any(|(skin, at, n)| {
        let least = pairs.skins.width(p.mesh, skin, at, n);
        let band = pairs.skins.across_widths(p.mesh, skin, (at, n));
        let mut widths = least.into_iter().chain(band.into_iter().flatten());
        widths.any(|(w, d, (lo, hi))| {
            let foot = sub(add(at, scale(d, (lo + hi) / 2.0)), scale(n, high));
            high < w - SAME_LENGTH && is_rib(p, foot, scale(n, high), (d, w))
        })
    })
}

/// True when the band over `foot`, `up` high and `wide` along `d`, is a rib: the plate goes on past
/// both of its sides, at the height that it has under the band. The thick end of a plate has the plate
/// on one side only, and a rib lower than it is wide is no wall, however steep its sides are
/// (CamCraftLabs#1436).
fn is_rib(p: &Part, foot: V, up: V, (d, wide): (V, f64)) -> bool {
    // A band no wider than the plate is thick is left to the other rules, as for a rim.
    if wide <= p.nominal + SAME_LENGTH || wide > RIB * p.nominal + SAME_LENGTH {
        return false;
    }
    let high = len(up);
    let up = unit(up);
    // A measure between two sides with draft is a little out of the level of the plate.
    let level = unit(sub(d, scale(up, dot(d, up))));
    let middle = LEVELS[1] * high;
    let from = add(foot, scale(up, middle));
    [level, scale(level, -1.0)].into_iter().all(|way| {
        // The side is beside the top: at half the height a side of 45 degrees is half the height
        // out. A strip of a round face has a lower face on both sides too, but no sides.
        let beside = |hit: &(f64, usize)| hit.0 <= (wide + high) / 2.0 + SAME_LENGTH;
        let Some((side, _)) = p.mesh.hit(from, way).filter(beside) else {
            return false;
        };
        let out = side + PAST * p.nominal.max(high);
        let down = scale(up, -1.0);
        p.mesh
            .hit(add(from, scale(way, out)), down)
            .is_some_and(|(fall, tri)| {
                (fall - middle).abs() <= LIKE_MOST * p.nominal
                    && p.mesh.tris.get(tri).is_some_and(|k| dot(k.n, up) > SQUARE)
            })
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
