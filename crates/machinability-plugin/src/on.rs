//! Which of the panel's buttons work now; the others are grey (`plugin_panel::switch`) and the text
//! beside them says why. A rating finds out once what each fix can do ([`of`]), and every drawing
//! asks for the chosen row and the step that shows ([`entries`]). The listener turns the fixes off
//! when the design changes ([`changed`]).
//! Provenance: our own rules; what a fix can do is the machinability crate's.

use crate::fixmore;
use crate::list::{FIXABLE, Kind, Model, Saved, find, kind};
use crate::make_it::ASK_ENTRY;
use crate::report::{Cell, LAYOUT};
use crate::steps::make::{Rating, no_room};
use crate::steps::{BACK, FIX, NEXT, OTHER, WHY};
use machinability::fix::{Pick, Target, targets};
use plugin_panel::switch::{cells, switched};
use serde::{Deserialize, Serialize};

/// The user storage key of the entries that are on in the panel, for the listener: a list with
/// spaces, which costs little of its fixed fuel.
pub const KEY: &str = "on";
const RELIEFS: [&str; 2] = ["fix-relieve-diagonal", "fix-relieve-side"];

/// What the fixes can do on a rated part.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct On {
    /// The round and the hole fixes take a design with one body.
    pub bodies: usize,
    /// The rows of sharp corners, each place, problem and the rule.
    pub round: Vec<Round>,
    /// The other fixes of a finding.
    pub places: Vec<Place>,
    /// Why the part gets no Make it page.
    pub no_page: Option<String>,
}

/// A row of sharp corners, and why **Fix chosen** can round none of them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Round {
    pub row: String,
    pub why: Option<String>,
}

/// The entries that can fix the finding (number from 1), and why a larger radius does not fit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub finding: usize,
    pub entries: Vec<String>,
    pub why: Option<String>,
}

impl On {
    /// Why no corner of `row` can be rounded.
    pub fn no_round(&self, row: &str) -> Option<&str> {
        let r = self.round.iter().find(|r| r.row == row)?;
        r.why.as_deref()
    }

    fn rounds(&self, row: &str) -> bool {
        self.round.iter().any(|r| r.row == row && r.why.is_none())
    }

    pub fn place(&self, finding: usize) -> Option<&Place> {
        self.places.iter().find(|p| p.finding == finding)
    }

    fn fixes(&self, finding: usize, entry: &str) -> bool {
        let on = |p: &Place| p.entries.iter().any(|e| e == entry);
        self.place(finding).is_some_and(on)
    }
}

/// What the fixes can do on the rating `r` of a design with `bodies` bodies, whose list is `m`.
pub fn of(r: &Rating, m: &Model, bodies: usize) -> On {
    let mut on = On {
        bodies,
        no_page: crate::make_it::few(r.brep.faces.len()).err(),
        ..On::default()
    };
    if r.one_body {
        on.round = round(r, m);
    }
    for o in r.offers.iter().filter(|o| o.ok) {
        let entry = fixmore::entry(o.action);
        let relief = RELIEFS.contains(&entry.as_str());
        if !relief && !r.one_body {
            continue;
        }
        let found = o.finding.checked_sub(1);
        let rule = found.and_then(|n| r.analysis.report.findings.get(n));
        let why = found.zip(rule).and_then(|(n, f)| no_room(r, &f.rule_id, n));
        let k = on.places.iter().position(|p| p.finding == o.finding);
        let k = k.unwrap_or_else(|| {
            on.places.push(Place {
                finding: o.finding,
                entries: Vec::new(),
                why: why.clone(),
            });
            on.places.len() - 1
        });
        if why.is_none() {
            on.places[k].entries.push(entry);
        }
    }
    on
}

/// The rows of the sharp corners. A corner alone may use its whole wall, but corners that are
/// rounded together share it (room.rs), so each row is asked with the corners that it takes.
fn round(r: &Rating, m: &Model) -> Vec<Round> {
    let Ok(all) = targets(r.brep, r.analysis, FIXABLE, &Pick::All) else {
        return Vec::new();
    };
    let ask = |row: &str, set: &[Target]| {
        let narrow = crate::room::room(r.brep, set, m.radius);
        let none = !set.is_empty() && narrow.len() >= set.len();
        let first = narrow.first().filter(|_| none);
        Round {
            row: row.to_string(),
            why: first.map(|b| b.why.clone()),
        }
    };
    let mut out = Vec::new();
    for rule in m.rules.iter().filter(|x| x.rule_id == FIXABLE) {
        out.push(ask(&rule.id, &all));
        for p in &rule.problems {
            let of = |numbers: &[usize]| -> Vec<Target> {
                let own = all.iter().filter(|t| numbers.contains(&t.number));
                own.cloned().collect()
            };
            out.push(ask(&p.id, &of(&p.findings)));
            for (place, n) in p.places.iter().zip(&p.findings) {
                out.push(ask(&place.id, &of(&[*n])));
            }
        }
    }
    out
}

/// The entries of the buttons that work in the panel `saved`, while the design is as it was rated.
pub fn entries(saved: &Saved) -> Vec<&'static str> {
    switched(&LAYOUT).filter(|e| works(saved, e)).collect()
}

fn works(saved: &Saved, entry: &str) -> bool {
    let m = &saved.model;
    let steps = m.steps.as_ref().filter(|s| !s.list.is_empty());
    match entry {
        FIX => steps.is_some_and(|s| s.way().is_some()),
        BACK => steps.is_some_and(|s| s.at > 0),
        NEXT => steps.is_some_and(|s| s.at + 1 < s.list.len()),
        WHY => steps.is_some(),
        OTHER => steps
            .and_then(|s| s.now())
            .is_some_and(|s| s.ways.len() > 1),
        "show-all" => !m.rules.is_empty(),
        _ => match &m.on {
            Some(on) => fix_works(m, on, saved.chosen.as_deref(), entry),
            // A panel of a version before the grey buttons: a press says what it cannot do.
            None => entry == ASK_ENTRY || !m.rules.is_empty(),
        },
    }
}

fn fix_works(m: &Model, on: &On, chosen: Option<&str>, entry: &str) -> bool {
    match entry {
        ASK_ENTRY => return on.no_page.is_none(),
        "fix-all" => {
            let rule = m.rules.iter().find(|r| r.rule_id == FIXABLE);
            return rule.is_some_and(|r| on.rounds(&r.id));
        }
        _ => {}
    }
    let Some((row, (rule, problem))) = chosen.and_then(|row| Some((row, find(m, row)?))) else {
        return false;
    };
    let Some((is, first)) = kind(row) else {
        return false;
    };
    match entry {
        "fix-row" => on.rounds(row),
        // One place stands for its whole problem.
        "fix-like" => on.rounds(
            problem
                .filter(|_| is == Kind::Finding)
                .map_or(row, |p| &p.id),
        ),
        _ if RELIEFS.contains(&entry) => {
            let of = |p: &crate::list::Problem| p.findings.iter().any(|n| on.fixes(*n, entry));
            match (is, problem) {
                (Kind::Finding, _) => on.fixes(first, entry),
                (_, Some(p)) => of(p),
                _ => rule.problems.iter().any(of),
            }
        }
        _ => on.fixes(first, entry),
    }
}

/// Whether the button `entry` changes the shape: it needs the design as it was rated.
fn is_fix(entry: &str) -> bool {
    entry.starts_with(FIX)
}

/// The flags of every button that can be grey, for the panel `saved`.
pub fn rows(saved: &Saved) -> Vec<(String, Cell)> {
    let old = saved.model.steps.as_ref().is_some_and(|s| s.old);
    let on = entries(saved);
    let shows = |e: &&str| on.contains(e) && !(old && is_fix(e));
    let (yes, no): (Vec<&str>, Vec<&str>) = switched(&LAYOUT).partition(shows);
    let mut out = cells(yes, true);
    out.extend(cells(no, false));
    out
}

/// What the design is to the panel, for the listener (listen.rs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Design {
    /// As it was rated.
    Rated,
    /// Another shape, or other data in it.
    Changed,
    /// Another design, or one without a rating.
    Other,
}

/// [`KEY`]'s text for the panel `saved`.
pub fn record(saved: &Saved) -> String {
    entries(saved).join(" ")
}

/// The flags that the listener writes; `record` is [`KEY`]'s text. A button that was off stays so.
/// Without a record the panel is of a version before the grey buttons, where all are on.
pub fn changed(record: Option<&str>, design: Design) -> Vec<(String, Cell)> {
    let on = |e: &str| match design {
        Design::Rated => true,
        Design::Changed => !is_fix(e),
        Design::Other => false,
    };
    let known: Vec<&str> = match record {
        Some(r) => r.split(' ').filter(|e| !e.is_empty()).collect(),
        None => switched(&LAYOUT).collect(),
    };
    // **Make it** checks the design first, so it works for each one that is not known to be large.
    let page = design != Design::Rated || known.contains(&ASK_ENTRY);
    let others = known.into_iter().filter(|e| *e != ASK_ENTRY);
    let mut out: Vec<(String, Cell)> = others.flat_map(|e| cells([e], on(e))).collect();
    out.extend(cells([ASK_ENTRY], page));
    out
}
