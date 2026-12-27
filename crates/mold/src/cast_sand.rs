//! CAST-THIN-SAND (CamCraftLabs#1406): sand that stands between two metal faces and is thinner
//! than the metal on each side of it, such as between two thick ribs. It gets hot right through,
//! and its steam goes into the metal, so the note says where to push a vent. It takes no points.
//! Provenance: our own geometry; the vent is one founder's practice (olfoundryman, a public
//! video; the place is in the rule's file). No source gives a size, so the measure is our own
//! choice, with its reason in docs/decisions/1406-thin-sand.md.

use crate::catalog::{f1, faces_near, t, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::sample::Field;
use crate::topo::middle;
use findings::{Confidence, Suggestion};
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

pub const RULE: &str = "CAST-THIN-SAND";

/// Two faces stand opposite each other when their normals are within about 25 degrees of
/// opposite (our own choice: the draft of both walls, and more).
const OPPOSITE: f64 = -0.9;
/// Faces closer than this, in mm, have no sand between them that a wire could go through, such
/// as the bends of a sheet or two bodies side by side (our own choice).
const CLOSED_MM: f64 = 1.0;
/// Directions across the gap in which it has to go on.
const ROUND: usize = 8;
/// Where the gap goes on it is at most this many times as wide (our own choice).
const SAME_GAP: f64 = 1.5;
/// Samples next to each other are at most about this many spacings apart: each is somewhere in
/// its own cube, and the cubes touch.
const NEXT: f64 = 2.5;
/// The finding names at most this many places beside the narrowest one.
const OTHERS: usize = 3;

/// A place where the sand is thin.
#[derive(Debug, Clone)]
pub struct Place {
    /// The least thickness of the sand, in mm.
    pub sand: f64,
    /// The thinner one of the two metal sections at `at`, in mm: near an edge a section measures
    /// less than the metal is thick.
    pub metal: f64,
    pub faces: Vec<usize>,
    /// A point in the sand, near the middle of the place.
    pub at: V,
}

/// The gap at one sample: its two faces, its width, the metal beside it and its middle.
struct Gap {
    faces: (usize, usize),
    sand: f64,
    metal: f64,
    at: V,
    /// The direction across the gap.
    n: V,
}

/// The width of the free space at `q` along `n`, when a face ends it on both sides.
fn width(mesh: &Mesh, q: V, n: V) -> Option<f64> {
    let (a, _) = mesh.hit(q, n)?;
    let (b, _) = mesh.hit(q, scale(n, -1.0))?;
    Some(a + b)
}

/// True when the gap round `at` goes on by its own width to every side, along two faces square
/// to `n`. So it is at least twice as wide and as deep as it is thick; a hole and a shallow
/// groove are not.
fn goes_on(mesh: &Mesh, at: V, n: V, sand: f64) -> bool {
    let k = (0..3)
        .min_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs()))
        .unwrap_or(0);
    let mut e = [0.0; 3];
    e[k] = 1.0;
    let u = unit(cross(n, e));
    let v = cross(n, u);
    (0..ROUND).all(|k| {
        // A little off the axes, so that no ray runs along an edge of the mesh.
        let a = 2.0 * PI * k as f64 / ROUND as f64 + 0.013;
        let way = add(scale(u, a.cos()), scale(v, a.sin()));
        if mesh.hit(at, way).is_some_and(|(d, _)| d <= sand) {
            return false;
        }
        let q = add(at, scale(way, sand));
        width(mesh, q, n).is_some_and(|w| w <= SAME_GAP * sand)
    })
}

/// True when two gaps are the same thin sand. No metal is between them, and they are near
/// enough: each goes on by its own width ([`goes_on`]), so two gaps with an opening between
/// them are farther apart than the sum of their widths. Samples may be farther apart than that,
/// and then the sand on the way between them has to be thin too.
fn same_sand(mesh: &Mesh, a: &Gap, b: &Gap, spacing: f64) -> bool {
    let way = sub(b.at, a.at);
    let far = len(way);
    let both = a.sand + b.sand;
    if far > both.max(NEXT * spacing) {
        return false;
    }
    if far <= 1e-6 {
        return true;
    }
    let to = scale(way, 1.0 / far);
    if mesh.hit(a.at, to).is_some_and(|(d, _)| d < far) {
        return false;
    }
    let least = a.sand.min(b.sand);
    let steps = (far / least).ceil() as usize;
    far <= both
        || (1..steps).all(|k| {
            let q = add(a.at, scale(way, k as f64 / steps as f64));
            width(mesh, q, a.n).is_some_and(|w| w <= SAME_GAP * a.sand.max(b.sand))
        })
}

/// The gaps in groups, one for each connected piece of thin sand. A gap that is in a group is
/// not looked at again, so the rays stay few.
fn connected(mesh: &Mesh, gaps: Vec<Gap>, spacing: f64) -> Vec<Vec<Gap>> {
    let mut left = gaps;
    let mut out = Vec::new();
    while let Some(first) = left.pop() {
        let mut group = vec![first];
        let mut next = 0;
        while let Some(g) = group.get(next) {
            let (same, other): (Vec<Gap>, Vec<Gap>) = left
                .into_iter()
                .partition(|b| same_sand(mesh, g, b, spacing));
            left = other;
            group.extend(same);
            next += 1;
        }
        out.push(group);
    }
    out
}

/// The places where the sand is thinner than `share` of the metal on each side, the narrowest
/// first.
pub fn places(mesh: &Mesh, field: &Field, share: f64) -> Vec<Place> {
    let mut of: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, s) in field.samples.iter().enumerate() {
        of.entry(s.face).or_default().push(i);
    }
    // The section on the other side is that at the sample nearest to the point that is met.
    let section = |face: usize, p: V| {
        let near = of.get(&face)?.iter().min_by(|a, b| {
            let gap = |i: usize| len(sub(field.samples[i].p, p));
            gap(**a).total_cmp(&gap(**b))
        })?;
        Some(field.section(*near))
    };
    let gap = |i: usize| {
        let s = &field.samples[i];
        let (d, k) = mesh.hit(add(s.p, scale(s.n, 1e-3)), s.n)?;
        let sand = d + 1e-3;
        let here = field.section(i);
        let other = mesh.tris.get(k)?;
        if sand < CLOSED_MM || sand >= share * here || dot(s.n, other.n) > OPPOSITE {
            return None;
        }
        let metal = here.min(section(other.face, add(s.p, scale(s.n, sand)))?);
        let at = add(s.p, scale(s.n, sand / 2.0));
        (sand < share * metal && goes_on(mesh, at, s.n, sand)).then(|| Gap {
            faces: (s.face.min(other.face), s.face.max(other.face)),
            sand,
            metal,
            at,
            n: s.n,
        })
    };
    let gaps = (0..field.samples.len()).filter_map(gap).collect();
    let mut out: Vec<Place> = connected(mesh, gaps, field.spacing)
        .into_iter()
        .filter_map(|all| {
            let least = all.iter().map(|g| g.sand).fold(f64::INFINITY, f64::min);
            let centre = middle(&all.iter().map(|g| g.at).collect::<Vec<_>>());
            let near = all.iter().min_by(|a, b| {
                let off = |g: &Gap| len(sub(g.at, centre));
                off(a).total_cmp(&off(b))
            })?;
            let faces: BTreeSet<usize> = all.iter().flat_map(|g| [g.faces.0, g.faces.1]).collect();
            Some(Place {
                sand: least,
                metal: near.metal,
                faces: faces.into_iter().collect(),
                at: near.at,
            })
        })
        .collect();
    // To a hundredth of a mm, so that equal gaps keep the order of their faces and places.
    let key = |p: &Place| (p.sand * 100.0).round() as i64;
    out.sort_by(|a, b| {
        key(a).cmp(&key(b)).then_with(|| {
            let at = |p: &Place| p.at.map(|x| (x * 100.0).round() as i64);
            a.faces.cmp(&b.faces).then_with(|| at(a).cmp(&at(b)))
        })
    });
    out
}

/// CAST-THIN-SAND: one note for the part, with the narrowest place and some of the others.
pub fn check(rules: &Rules, mesh: &Mesh, field: &Field) -> Result<Vec<Hit>, String> {
    let share = rules.limit(RULE, "sand_of_metal")?;
    let all = places(mesh, field, share);
    let Some((first, rest)) = all.split_first() else {
        return Ok(Vec::new());
    };
    let named: Vec<String> = rest.iter().take(OTHERS).map(|p| p3(p.at)).collect();
    let named = named.join(", ");
    let extra = match rest.len() {
        0 => String::new(),
        n if n <= OTHERS => tr!("cast_sand.also", places = named),
        _ => tr!("cast_sand.more", places = named),
    };
    Ok(vec![hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what: tr!(
                "cast_sand.what",
                faces = face_list(&first.faces),
                sand = f1(first.sand),
                metal = f1(first.metal)
            ),
            detail: faces_near(&first.faces, first.at),
            measure: None,
            extra,
            first_fix: Some(Suggestion {
                fix: tr!("cast_sand.fix", at = p3(first.at)),
                trade_off: t("cast_sand.cost").into(),
                confidence: Confidence::Sure,
            }),
            faces: all.iter().flat_map(|p| p.faces.iter().copied()).collect(),
            at: first.at,
        },
    )])
}
