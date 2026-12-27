//! MOLD-FLOW of the machine fit (CamCraftLabs#233, the way of the melt of CamCraftLabs#1471):
//! the way of the melt inside the part against the material's production limit or the user's
//! measured ratio. Provenance: our own code; the limits and their sources are in data/mold/.

use crate::catalog::{f0, f1, f2, t, tr};
use crate::fit::{Ctx, Fit, finding, known};
use crate::melt;
use crate::mesh::Tri;
use findings::Severity;

/// MOLD-FLOW: the way of the melt inside the part (CamCraftLabs#1471), from the gate over the
/// part's own voxels, with the flow ratio added up piece by piece where the wall changes; the
/// straight line from the gate is kept when the mesh does not allow the way, and the check says
/// so. A ratio above the limit is too long on any machine (Rees and Catoen); below it, no source
/// gives the ratio for a hand or air machine (OPEN-FLOW-HAND): the finding is a note and a fill
/// test decides. A ratio the user measured on their own press and plastic takes the place of the
/// production limit and is named as measured. Geometry and no flow simulation: no pressure, no
/// cooling.
pub(crate) fn flow(c: &Ctx, tris: &[Tri], fit: &mut Fit) -> Result<(), String> {
    let Some(rule) = c.rule("MOLD-FLOW") else {
        return Ok(());
    };
    let Some(f) = c.job.flow else {
        fit.notes.push(t("fit.flow.no_gate").into());
        return Ok(());
    };
    if !(f.wall_mm.is_finite() && f.wall_mm > 0.0) {
        return Err(t("fit.flow.wall").into());
    }
    if f.measured.is_some_and(|m| !m.is_finite() || m <= 0.0) {
        return Err(t("fit.flow.measured_bad").into());
    }
    let (len, ratio, notes) = match melt::way(tris, f.gate, f.wall_mm, c.job.pull) {
        Ok(w) => {
            let len = w.fill.length[w.worst];
            let ratio = w.fill.ratio[w.worst];
            let mut notes = vec![tr!("fit.flow.grid", h = f2(w.fill.grid.h))];
            if !w.last.is_empty() {
                let places = w
                    .last
                    .iter()
                    .map(|&i| {
                        let p = w.fill.grid.centre(i);
                        tr!(
                            "fit.flow.last.place",
                            x = f1(p[0]),
                            y = f1(p[1]),
                            z = f1(p[2]),
                            len = f1(w.fill.length[i])
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                notes.push(tr!("fit.flow.last", places = places));
            }
            for m in &w.meets {
                notes.push(match &m.hole {
                    Some(h) => tr!(
                        "fit.flow.meet.hole",
                        x = f1(m.at[0]),
                        y = f1(m.at[1]),
                        z = f1(m.at[2]),
                        len = f1(m.from_gate_mm),
                        d = f1(h.across_mm)
                    ),
                    None => tr!(
                        "fit.flow.meet",
                        x = f1(m.at[0]),
                        y = f1(m.at[1]),
                        z = f1(m.at[2]),
                        len = f1(m.from_gate_mm)
                    ),
                });
            }
            (len, ratio, notes)
        }
        Err(why) => {
            // The mesh does not allow the way: the straight line from the gate is kept, and the
            // check says so (CamCraftLabs#1471).
            let len = tris
                .iter()
                .flatten()
                .map(|p| {
                    let d = [p[0] - f.gate[0], p[1] - f.gate[1], p[2] - f.gate[2]];
                    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
                })
                .fold(0.0, f64::max);
            let ratio = len / f.wall_mm;
            let why = match why {
                melt::NoWay::NoInside => t("fit.flow.no_inside").to_string(),
                melt::NoWay::Unsolid => t("fit.flow.unsolid").to_string(),
                melt::NoWay::Coarse => t("fit.flow.coarse").to_string(),
                melt::NoWay::GateOff => t("fit.flow.gate_off").to_string(),
                melt::NoWay::Reach(r) => tr!("fit.flow.reach_low", percent = f0(100.0 * r)),
            };
            let note = tr!(
                "fit.flow.fallback",
                why = why,
                len = f1(len),
                ratio = f0(ratio)
            );
            (len, ratio, vec![note])
        }
    };
    fit.flow_ratio = Some(ratio);
    fit.notes.extend(notes);
    // The limit: the ratio a test shot reached on the user's own press and plastic when they
    // gave one, else the material's production limit from its source.
    let (lim, values) = match f.measured {
        Some(m) => (m, vec![]),
        None => {
            let Some(lim_v) = known(c.material, "flow_ratio") else {
                fit.notes
                    .push(tr!("fit.flow.no_ratio", material = c.material.name));
                return Ok(());
            };
            let Some(lim) = lim_v.max.or(lim_v.min) else {
                fit.notes
                    .push(tr!("fit.flow.ratio_text", material = c.material.name));
                return Ok(());
            };
            (lim, vec![lim_v])
        }
    };
    let path = tr!(
        "fit.flow.path",
        len = f1(len),
        wall = f1(f.wall_mm),
        ratio = f0(ratio)
    );
    let open = rule.open.join(", ");
    let (severity, what, sure) = if ratio > lim {
        let what = if f.measured.is_some() {
            tr!("fit.flow.measured_over", path = path, lim = lim)
        } else {
            tr!(
                "fit.flow.above",
                path = path,
                lim = lim,
                material = c.material.name
            )
        };
        (rule.severity, what, true)
    } else {
        let what = if let Some(m) = f.measured {
            tr!("fit.flow.measured_within", path = path, lim = m)
        } else {
            tr!(
                "fit.flow.within",
                path = path,
                lim = lim,
                machine = c.machine.name,
                open = open
            )
        };
        (Severity::Note, what, false)
    };
    fit.findings.push(finding(
        c,
        "MOLD-FLOW",
        rule,
        severity,
        what,
        Some(format!("{ratio:.0}:1")),
        Some(format!("{lim}:1")),
        &values,
        sure,
    ));
    Ok(())
}
