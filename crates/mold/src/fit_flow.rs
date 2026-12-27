//! MOLD-FLOW of the machine fit (CamCraftLabs#233, #1471): length over wall along the way of the melt
//! inside the part (`melt`), against the ratio that a test shot reached, or the material's production
//! limit. The way is the one with the smallest sum, so a ratio above the production limit (Rees and
//! Catoen) is too long on any machine. Below it no source gives the ratio for a hand or air machine
//! (OPEN-FLOW-HAND): the finding is a note and a fill test decides. A part whose mesh does not allow
//! the method gets the straight line from the gate on the nominal wall, and a note that says so.
//! Provenance: our own code; the limits and their sources are in the data.

use crate::catalog::{f0, f1, t, tr};
use crate::fit::{Ctx, Fit, Flow, finding, known};
use crate::melt::{self, Melt, Miss};
use crate::mesh::Tri;
use findings::Severity;

pub(crate) fn flow(c: &Ctx, tris: &[Tri], fit: &mut Fit) -> Result<(), String> {
    let Some(rule) = c.rule("MOLD-FLOW") else {
        return Ok(());
    };
    let Some(f) = c.job.flow else {
        fit.notes.push(t("fit.flow.no_gate").into());
        return Ok(());
    };
    let above_zero = |x: f64| x.is_finite() && x > 0.0;
    if !above_zero(f.wall_mm) {
        return Err(t("fit.flow.wall").into());
    }
    if f.measured.is_some_and(|m| !above_zero(m)) {
        return Err(t("fit.flow.measured.number").into());
    }
    let (ratio, path) = way(c, tris, &f, fit);
    fit.flow_ratio = Some(ratio);
    let lim_v = known(c.material, "flow_ratio");
    let (lim, sources) = match (f.measured, lim_v) {
        (Some(m), _) => (m, vec![]),
        (None, None) => {
            fit.notes
                .push(tr!("fit.flow.no_ratio", material = c.material.name));
            return Ok(());
        }
        (None, Some(v)) => match v.max.or(v.min) {
            Some(lim) => (lim, vec![v]),
            None => {
                fit.notes
                    .push(tr!("fit.flow.ratio_text", material = c.material.name));
                return Ok(());
            }
        },
    };
    let over = ratio > lim;
    let what = match (f.measured.is_some(), over) {
        (true, true) => tr!("fit.flow.measured.above", path = path, lim = lim),
        (true, false) => tr!("fit.flow.measured.within", path = path, lim = lim),
        (false, true) => tr!(
            "fit.flow.above",
            path = path,
            lim = lim,
            material = c.material.name
        ),
        (false, false) => tr!(
            "fit.flow.within",
            path = path,
            lim = lim,
            machine = c.machine.name,
            open = rule.open.join(", ")
        ),
    };
    let what = match &fit.melt {
        Some(m) => last(m, what),
        None => what,
    };
    let limit = if f.measured.is_some() {
        tr!("fit.flow.measured.limit", lim = lim)
    } else {
        format!("{lim}:1")
    };
    let severity = if over { rule.severity } else { Severity::Note };
    let measure = Some(format!("{ratio:.0}:1"));
    fit.findings.push(finding(
        c,
        "MOLD-FLOW",
        rule,
        severity,
        what,
        measure,
        Some(limit),
        &sources,
        over,
    ));
    if let Some(m) = &fit.melt {
        let lines = crate::gate_weld::line_findings(&c.t.rules, &m.weld_lines)?;
        fit.findings.extend(lines);
    }
    Ok(())
}

/// The ratio and the words for the way: inside the part, or the straight line with a note why.
fn way(c: &Ctx, tris: &[Tri], f: &Flow, fit: &mut Fit) -> (f64, String) {
    let miss = match melt::melt(tris, f.gate, f.wall_mm, c.job.pull) {
        Ok(m) => {
            if let Some(p) = m.last.first() {
                let (ratio, len) = (p.ratio, p.length_mm);
                fit.melt = Some(m);
                let words = tr!("fit.flow.inside", len = f1(len), ratio = f0(ratio));
                return (ratio, words);
            }
            Miss::Thin
        }
        Err(miss) => miss,
    };
    fit.notes.push(
        t(match miss {
            Miss::Gate => "fit.flow.straight.gate",
            Miss::Mesh => "fit.flow.straight.mesh",
            Miss::Thin => "fit.flow.straight.thin",
        })
        .into(),
    );
    let len = melt::straight(tris, f.gate);
    let ratio = len / f.wall_mm;
    let words = tr!(
        "fit.flow.path",
        len = f1(len),
        wall = f.wall_mm,
        ratio = f0(ratio)
    );
    (ratio, words)
}

/// The finding's words with the places that fill last, and that this is no flow simulation.
fn last(m: &Melt, what: String) -> String {
    let at = |p: &melt::Place| format!("({:.1}, {:.1}, {:.1})", p.at[0], p.at[1], p.at[2]);
    let places: Vec<String> = m.last.iter().map(at).collect();
    tr!("fit.flow.last", what = what, places = places.join(", "))
}
