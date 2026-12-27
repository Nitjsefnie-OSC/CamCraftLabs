//! CAST-RISER of the casting part check (CamCraftLabs#235): a feeder on each thick section, or the
//! finding that none can stand there, with the way of the feed from the nearest place that can
//! have one (`cast_path`, CamCraftLabs#1406).
//! Provenance: our own geometry; the rule and its sources are in data/mold/rules/CAST-RISER.json.

use crate::cast::Feeder;
use crate::cast_path::{NARROW, Voxels, Way, own_top, way};
use crate::catalog::{f1, faces_near, sentences, t, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::sample::Field;
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, len, scale, sub};

/// Voxels in the nominal wall, for the way of the feed.
const PER_WALL: f64 = 4.0;

/// The feeders of the thick sections `thick`, the faces of those that can have none, and the
/// findings.
pub struct Risers {
    pub hits: Vec<Hit>,
    pub feeders: Vec<Feeder>,
    pub unfed: Vec<Vec<usize>>,
}

pub fn check(
    rules: &Rules,
    (brep, mesh, field): (&Brep, &Mesh, &Field),
    thick: Vec<Hit>,
    nominal: f64,
    pull: V,
) -> Risers {
    let (mut hits, mut feeders, mut without) = (Vec::new(), Vec::new(), Vec::new());
    for h in thick {
        // Or the top is no part of the thick faces, but their metal goes straight up to it.
        let place = top_point(mesh, field, &h.faces, pull)
            .or_else(|| top_above((mesh, field), &h.faces, &feeders, pull));
        match place {
            Some((at, section)) => {
                hits.push(riser_note(rules, &h, section));
                stand(&mut feeders, at, section, h.faces);
            }
            None => without.push(h),
        }
    }
    if !without.is_empty() {
        let heaviest = heaviest(brep, mesh, field, pull);
        let places = if feeders.is_empty() {
            heaviest.as_slice()
        } else {
            &feeders
        };
        let voxels = Voxels::new(mesh, nominal / PER_WALL);
        for h in &without {
            let way = heart(field, &h.faces).and_then(|p| way((&voxels, mesh), p, places, pull));
            hits.push(unfed_hit(rules, h, way));
        }
    }
    Risers {
        hits,
        feeders,
        unfed: without.into_iter().map(|h| h.faces).collect(),
    }
}

/// A feeder for the thick section behind `faces`, of `section` mm, at `at`. Two sections under one
/// top, such as the sides of a boss in two groups, share the one that stands there.
fn stand(feeders: &mut Vec<Feeder>, at: V, section: f64, faces: Vec<usize>) {
    if let Some(f) = feeders.iter_mut().find(|f| shared(f, at, section)) {
        f.section = f.section.max(section);
        f.faces.extend(faces);
    } else {
        feeders.push(Feeder { at, section, faces });
    }
}

/// True when a section of `section` mm with its place at `at` can use the feeder `f`.
fn shared(f: &Feeder, at: V, section: f64) -> bool {
    len(sub(f.at, at)) < f.section.max(section) / 2.0
}

/// The free top straight above the thickest section behind `faces`, and that section. The wall of a
/// boss with a hole is about as thick all round, and which place reads the most is chance: one
/// under a feeder that stands already goes first, so that the side and the hole share it.
fn top_above(
    (mesh, field): (&Mesh, &Field),
    faces: &[usize],
    feeders: &[Feeder],
    pull: V,
) -> Option<(V, f64)> {
    let thickest = heart(field, faces)?;
    let section = thickest.1;
    let under = |p: V| {
        feeders.iter().any(|f| {
            let d = sub(f.at, p);
            shared(f, add(p, scale(pull, dot(d, pull))), section)
        })
    };
    let fed = hearts(field, faces)
        .filter(|(p, s)| *s >= NARROW * section && under(*p))
        .filter_map(|h| own_top(mesh, h, pull))
        .find(|top| feeders.iter().any(|f| shared(f, *top, section)));
    let top = fed.or_else(|| own_top(mesh, thickest, pull))?;
    Some((top, section))
}

/// The middle of the section behind each sample of `faces`, and that section.
fn hearts<'a>(field: &'a Field, faces: &'a [usize]) -> impl Iterator<Item = (V, f64)> + 'a {
    let of = |i: &usize| faces.contains(&field.samples[*i].face);
    (0..field.samples.len()).filter(of).map(|i| {
        let (s, section) = (&field.samples[i], field.section(i));
        (sub(s.p, scale(s.n, section / 2.0)), section)
    })
}

/// The middle of the thickest section behind `faces`, and that section.
fn heart(field: &Field, faces: &[usize]) -> Option<(V, f64)> {
    hearts(field, faces).max_by(|a, b| a.1.total_cmp(&b.1))
}

/// The heaviest place of the part that an open feeder can stand on.
pub fn heaviest(brep: &Brep, mesh: &Mesh, field: &Field, pull: V) -> Option<Feeder> {
    let all: Vec<usize> = brep.faces.iter().map(|f| f.id).collect();
    top_point(mesh, field, &all, pull).map(|(at, section)| Feeder {
        at,
        section,
        faces: Vec::new(),
    })
}

/// The thickest place among `faces` that looks up the pull (within about 8 degrees) with
/// nothing of the part above it: where an open feeder can stand.
fn top_point(mesh: &Mesh, field: &Field, faces: &[usize], pull: V) -> Option<(V, f64)> {
    let mut best: Option<(V, f64)> = None;
    for (i, sm) in field.samples.iter().enumerate() {
        if !faces.contains(&sm.face) || dot(sm.n, pull) < 0.99 {
            continue;
        }
        if mesh.blocked(add(sm.p, scale(sm.n, 1e-3)), pull) {
            continue;
        }
        let sec = field.section(i);
        if best.is_none_or(|(_, b)| sec > b + 1e-9) {
            best = Some((sm.p, sec));
        }
    }
    best
}

fn riser_note(rules: &Rules, h: &Hit, section: f64) -> Hit {
    let what = tr!(
        "cast_check.riser",
        faces = face_list(&h.faces),
        section = format!("{section:.2}")
    );
    riser(rules, h, Some(Severity::Note), what, String::new())
}

fn unfed_hit(rules: &Rules, h: &Hit, way: Option<Way>) -> Hit {
    let way = match way {
        None => String::new(),
        Some(Way {
            feeder,
            neck: Some((at, thick)),
        }) => tr!(
            "cast_path.narrow",
            feeder = p3(feeder),
            thick = f1(thick),
            at = p3(at)
        ),
        Some(Way { feeder, neck: None }) => tr!("cast_path.open", feeder = p3(feeder)),
    };
    let what = tr!("cast_check.unfed", faces = face_list(&h.faces));
    let extra = sentences(&[t("cast_check.unfed_fix").to_string(), way]);
    riser(rules, h, None, what, extra)
}

fn riser(rules: &Rules, h: &Hit, severity: Option<Severity>, what: String, extra: String) -> Hit {
    let why = &h.finding.why;
    hit(
        rules,
        HitSpec {
            rule: "CAST-RISER",
            severity,
            what,
            detail: faces_near(&h.faces, h.at),
            measure: why.measured.clone().zip(why.limit.clone()),
            extra,
            first_fix: None,
            faces: h.faces.clone(),
            at: h.at,
        },
    )
}
