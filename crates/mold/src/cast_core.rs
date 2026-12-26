//! CAST-CORE-FLOAT (CamCraftLabs#1406): the weight that the metal lifts each sand core of a sand
//! casting with, and whether the core is held at one end only. `cast_space` finds the cores.
//! Provenance: the lift is the metal that the core displaces less the core itself (Archimedes;
//! Machinery's Handbook, 31st ed., p. 1500), and one print is not enough for a core with a free
//! end (Wikipedia, Core (manufacturing), Chaplets); links in the rule's file.

use crate::cast::Feeder;
use crate::cast_feed::{LB_IN3_PER_G_CM3, density_lb_in3};
use crate::cast_space::cores;
use crate::catalog::{f0, f1, faces_near, sentences, t, tr};
use crate::data::Row;
use crate::fit::MM_PER_IN;
use crate::hit::{Hit, HitSpec, hit};
use crate::rules::Rules;
use crate::section::square_to;
use findings::Severity;
use machinability::geom::{Mesh, V, dot, sub};

pub const RULE: &str = "CAST-CORE-FLOAT";
const IN3_PER_FT3: f64 = 1728.0;
const G_PER_LB: f64 = 453.592_37;

/// CAST-CORE-FLOAT: costly for a long core with a free end or with no opening, else a note.
/// `feeders` are the places for a feeder on the part.
pub fn check(
    rules: &Rules,
    mesh: &Mesh,
    row: &Row,
    feeders: &[Feeder],
    pull: V,
) -> Result<Vec<Hit>, String> {
    // Every metal of the sand process has a density; without one there is no lift to give.
    let Some((metal, _)) = density_lb_in3(row) else {
        return Ok(Vec::new());
    };
    let sand = rules.limit(RULE, "sand_lb_ft3")? / IN3_PER_FT3;
    let least = rules.limit(RULE, "least_lift_g")?;
    let drilled = rules.limit(RULE, "drilled_below_mm")?;
    let mut out = Vec::new();
    for c in cores(mesh, pull) {
        let lift = c.volume_mm3 / MM_PER_IN.powi(3) * (metal - sand) * G_PER_LB;
        // A narrow hole is drilled after casting; one with no opening cannot be.
        if lift < least || (c.width < drilled && !c.openings.is_empty()) {
            continue;
        }
        let free = !c.is_held();
        let costly = free && c.is_long();
        let held = match c.openings.len() {
            0 => t("cast_core.held.none").to_string(),
            1 => t("cast_core.held.one").to_string(),
            n if free => tr!("cast_core.held.same", n = n),
            n => tr!("cast_core.held.both", n = n),
        };
        let below = free
            && !c.openings.is_empty()
            && feeders.iter().any(|f| {
                !f.faces.is_empty()
                    && dot(sub(f.at, c.far), pull) > 0.0
                    && square_to(sub(f.at, c.far), pull) <= f.section
            });
        let weights = tr!(
            "cast_core.why",
            metal = f1(metal / LB_IN3_PER_G_CM3),
            sand = f1(sand / LB_IN3_PER_G_CM3)
        );
        let feeder = if below { t("cast_core.feeder") } else { "" };
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: (!costly).then_some(Severity::Note),
                what: tr!(
                    "cast_core.what",
                    cm3 = f0(c.volume_mm3 / 1000.0),
                    lift = f0(lift),
                    held = held
                ),
                detail: faces_near(&c.faces, c.at),
                measure: costly.then(|| {
                    (
                        tr!("cast_core.measure", lift = f0(lift)),
                        t("cast_core.limit").to_string(),
                    )
                }),
                extra: sentences(&[weights, feeder.to_string()]),
                first_fix: None,
                faces: c.faces,
                at: c.at,
            },
        ));
    }
    Ok(out)
}
