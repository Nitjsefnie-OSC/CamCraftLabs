//! What the fix buttons of the tab All do now, as text in its list (CamCraftLabs#309): under the chosen
//! line what **Fix chosen** does there, the other ways (a click takes one), and why a button is grey;
//! without a chosen line what **Fix all corners** does. The ways are those of the tab Fix (ways.rs), so the two tabs
//! promise the same (CamCraftLabs#1498).
//! Provenance: our own wording and order.

use crate::clean::INFO_ROW;
use crate::list::{FIXABLE, Model, Saved, find, kind};
use crate::steps::Way;
use crate::steps::make::sentence;
use crate::text::{t, tf};
use crate::ways::{self, ROUND};
use plugin_panel::Item;

/// The number of the first row of a sentence here: the clean rows of the list count from 0.
pub const FIRST_INFO: usize = 1000;

/// The button that rounds every sharp corner.
const ALL: &str = "button.fix-all";

/// The row id of a sentence that a click does nothing on.
pub fn info(text: impl Into<String>, indent: i64) -> Item {
    Item::new(format!("{INFO_ROW}{FIRST_INFO}"), text, indent)
}

/// "Fix chosen: rounds 8 corners": the button and what it does.
pub fn named(button: &'static str, way: &Way) -> String {
    said(button, &way.text.join(" "))
}

/// What a button does, or why it is grey, after its name.
fn said(button: &'static str, what: &str) -> String {
    tf("fix.area.named", &[("button", &t(button)), ("what", &what)])
}

/// The line while no row is chosen: what **Fix all corners** does or why it is grey.
fn nothing_chosen(m: &Model) -> Vec<Item> {
    if m.rules.is_empty() {
        return Vec::new();
    }
    let corners = m.rules.iter().find(|x| x.rule_id == FIXABLE);
    let on = m.on.as_ref();
    let round = corners.and_then(|x| on?.round(&x.id));
    let why = match (corners, round) {
        (_, Some(way)) => Some(named(ALL, way)),
        (Some(x), None) => on.and_then(|on| on.why(&x.id)).map(|w| said(ALL, w)),
        (None, None) => Some(said(ALL, t("fix.area.no_corners"))),
    };
    why.map(|text| info(text, 0)).into_iter().collect()
}

/// What the buttons do on the chosen row of the panel `saved`, or on the part when there is none.
pub fn items(saved: &Saved) -> Vec<Item> {
    let m = &saved.model;
    let found = saved
        .chosen
        .as_deref()
        .and_then(|row| find(m, row).map(|(rule, _)| (rule, row)));
    let Some((rule, row)) = found else {
        return nothing_chosen(m);
    };
    // A list of a version before the ways: nothing here knows what a button would do.
    let Some(on) = &m.on else {
        return vec![info(t("step.press"), 1)];
    };
    let corner = rule.rule_id == FIXABLE;
    let all = on.ways(row);
    let mut out = Vec::new();
    let square = corner && all.len() > 1 && all.first().is_some_and(|w| w.entry != ROUND);
    if square {
        out.push(info(t("fix.area.square"), 1));
    }
    let taken = ways::chosen(saved);
    out.extend(taken.map(|w| info(named("button.fix-row", w), 1)));
    for (k, way) in all.iter().enumerate() {
        if Some(way) != taken {
            let text = tf("fix.area.other", &[("what", &way.text.join(" "))]);
            out.push(Item::new(ways::row(k), text, 1));
        }
    }
    // What a relief costs, once for both shapes.
    if corner && all.iter().any(|w| w.entry != ROUND) {
        out.push(info(cost(), 1));
    }
    if corner && all.len() > 1 && all.iter().any(|w| w.entry == ROUND) {
        out.push(info(t("fix.area.which"), 1));
    }
    let why = on.why(row);
    out.extend(why.map(|why| info(why, 1)));
    if all.is_empty() {
        if why.is_none() {
            out.push(info(t("step.no_button"), 1));
        }
        out.extend(by_hand(m, row, &rule.rule_id));
    }
    if !corner {
        out.push(info(said("button.fix-like", t("fix.area.corners_only")), 1));
    }
    out
}

/// What a corner relief costs, as a sentence of its own: the findings say it after a "; ".
fn cost() -> String {
    let text = machinability::relief::cost();
    let mut rest = text.trim_start_matches([';', ' ']).chars();
    let first = rest.next().into_iter().flat_map(char::to_uppercase);
    sentence(&first.chain(rest.clone()).collect::<String>())
}

/// The changes to make by hand on a row without a button: why each fix cannot be here
/// (CamCraftLabs#312), else the rule's suggestions.
fn by_hand(m: &Model, row: &str, rule: &str) -> Vec<Item> {
    let number = kind(row).map(|(_, n)| n);
    let fixes = m.fixes.iter().find(|f| Some(f.finding) == number);
    if let Some(f) = fixes {
        return f.lines.iter().map(|l| info(format!("- {l}"), 1)).collect();
    }
    let rules = machinability::rules::rules().ok();
    let def = rules.as_ref().and_then(|r| r.rules.get(rule));
    let Some(suggestions) = def.map(|d| &d.suggestions).filter(|s| !s.is_empty()) else {
        return Vec::new();
    };
    let mut out = vec![info(t("fix.area.suggested"), 1)];
    let each = suggestions.iter().map(|s| info(format!("- {}", s.fix), 1));
    out.extend(each);
    out
}

/// The texts of [`items`], for the reply of a click.
pub fn chosen(saved: &Saved) -> Vec<String> {
    items(saved).into_iter().map(|i| i.text).collect()
}
