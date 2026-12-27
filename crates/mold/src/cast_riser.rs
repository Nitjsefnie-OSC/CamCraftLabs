//! CAST-RISER of the casting part check (CamCraftLabs#235): a feeder on each thick section, on a
//! face of its own or on the free top straight above it (CamCraftLabs#1424), or the finding that none
//! can stand there, with the way of the feed from the best place that can have one (`cast_path`,
//! CamCraftLabs#1406).
//! Provenance: our own geometry; the rule and its sources are in data/mold/rules/CAST-RISER.json.

use crate::cast::Feeder;
use crate::cast_path::{Way, own_top, way};
use crate::cast_square::Square;
use crate::catalog::{f1, faces_near, sentences, t, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::sample::Field;
use crate::voxels::Grid;
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, len, scale, sub};

/// Voxels in the nominal wall, for the way of the feed.
const PER_WALL: f64 = 4.0;
/// At most about this many voxels in the box round the part for it: more than the fill estimate has,
/// because a thin web of a large part has to be some voxels across (CamCraftLabs#1424).
const MOST: f64 = 320_000.0;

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
) -> Result<Risers, String> {
    let reach = rules.limit("CAST-JUNCTION", "feed_distance_ratio")?;
    let (mut hits, mut feeders) = (Vec::new(), Vec::<Feeder>::new());
    let (mut low, mut without) = (Vec::new(), Vec::new());
    for h in thick {
        match top_point(mesh, field, &h.faces, pull) {
            Some((at, section)) => {
                hits.push(riser_note(rules, &h, section));
                feeders.push(Feeder {
                    at,
                    section,
                    faces: h.faces,
                });
            }
            None => low.push(h),
        }
    }
    // The faces of these do not look up the pull, such as the side of a boss: its top may be free.
    for h in low {
        let heart = heart(field, &h.faces);
        let top = heart.and_then(|c| Some((own_top(mesh, c, pull)?, c.1)));
        let Some((at, section)) = top else {
            without.push(h);
            continue;
        };
        hits.push(riser_note(rules, &h, section));
        // The sides of one section, such as the outside and the hole of a boss, have one top: one
        // feeder stands there and feeds as far as it does a junction.
        let on = face_under(mesh, at, pull);
        match feeders.iter_mut().find(|f| {
            let apart = len(sub(f.at, at));
            let thicker = f.section.max(section);
            apart < thicker || (face_under(mesh, f.at, pull) == on && apart <= reach * thicker)
        }) {
            Some(f) => {
                f.section = f.section.max(section);
                f.faces.extend(h.faces);
            }
            None => feeders.push(Feeder {
                at,
                section,
                faces: h.faces,
            }),
        }
    }
    if !without.is_empty() {
        let heaviest = heaviest(brep, mesh, field, pull);
        let places = if feeders.is_empty() {
            heaviest.as_slice()
        } else {
            &feeders
        };
        let ways = Ways::new(mesh, places, nominal, pull);
        for h in &without {
            let way = heart(field, &h.faces).and_then(|c| ways.as_ref()?.from(c));
            hits.push(unfed_hit(rules, h, way));
        }
    }
    Ok(Risers {
        hits,
        feeders,
        unfed: without.into_iter().map(|h| h.faces).collect(),
    })
}

/// The face of the part that a feeder at `at` stands on.
fn face_under(mesh: &Mesh, at: V, pull: V) -> Option<usize> {
    let (_, i) = mesh.hit(sub(at, scale(pull, 1e-3)), pull)?;
    mesh.tris.get(i).map(|t| t.face)
}

/// The part, its voxels and the places for a feeder, turned square to the part's own sides, so that
/// the way does not depend on how the part is turned about the pull.
struct Ways {
    square: Square,
    mesh: Mesh,
    grid: Grid,
    places: Vec<Feeder>,
}

impl Ways {
    fn new(mesh: &Mesh, places: &[Feeder], nominal: f64, pull: V) -> Option<Ways> {
        let square = Square::of(mesh, pull)?;
        let mesh = square.mesh(mesh);
        let size = Grid::size_within(&mesh, nominal / PER_WALL, MOST);
        let turned = |f: &Feeder| Feeder {
            at: square.turn(f.at),
            ..f.clone()
        };
        Some(Ways {
            grid: Grid::build(&mesh, size),
            places: places.iter().map(turned).collect(),
            square,
            mesh,
        })
    }

    /// The way from the place `heart` of `section` mm, in the part's own frame.
    fn from(&self, (heart, section): (V, f64)) -> Option<Way> {
        let on = (&self.grid, &self.mesh);
        let start = (self.square.turn(heart), section);
        let found = way(on, start, &self.places, [0.0, 0.0, 1.0])?;
        Some(Way {
            feeder: self.square.back(found.feeder),
            neck: found.neck.map(|(at, thick)| (self.square.back(at), thick)),
        })
    }
}

/// The middle of the thickest section behind `faces`, and that section.
fn heart(field: &Field, faces: &[usize]) -> Option<(V, f64)> {
    let of = |i: &usize| faces.contains(&field.samples[*i].face);
    let i = (0..field.samples.len())
        .filter(of)
        .max_by(|a, b| field.section(*a).total_cmp(&field.section(*b)))?;
    let (s, section) = (&field.samples[i], field.section(i));
    Some((sub(s.p, scale(s.n, section / 2.0)), section))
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
