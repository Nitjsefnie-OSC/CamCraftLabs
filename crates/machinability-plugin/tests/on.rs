//! The buttons that cannot work now are grey, and the panel says why: on real parts, for each step
//! and each kind of row, for several bodies, a changed design and a panel of an older version.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::Settings;
use machinability_plugin::list::{FIXABLE, Saved};
use machinability_plugin::listen;
use machinability_plugin::on::{self, Design};
use machinability_plugin::report::{Cell, LAYOUT, screen};
use machinability_plugin::steps::{BACK, FIX, NEXT, OTHER, WHY};
use plugin_panel::switch::{path, switched};
use serde_json::json;
use std::collections::BTreeMap;

fn saved(name: &str, bodies: usize) -> Saved {
    let p = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let names: Vec<String> = (1..=bodies).map(|n| format!("Part {n}")).collect();
    let rated = machinability_plugin::rate(&text, &Settings::default(), &names, &[]);
    Saved {
        model: rated.expect("rated").model,
        view: Default::default(),
        chosen: None,
        status: String::new(),
    }
}

fn demo() -> Saved {
    saved("machinability_demo", 1)
}

/// The flags as the panel gets them.
fn flags(s: &Saved) -> BTreeMap<String, bool> {
    let flag = |(path, cell): (String, Cell)| match cell {
        Cell::Flag(on) => Some((path.trim_start_matches("/on/").to_string(), on)),
        _ => None,
    };
    screen(s).into_iter().filter_map(flag).collect()
}

fn is_on(s: &Saved, entry: &str) -> bool {
    flags(s)[entry]
}

fn text(s: &Saved, table: &str) -> String {
    let start = format!("/{table}/");
    let of = |(path, cell): &(String, Cell)| match cell {
        Cell::Text(t) if path.starts_with(&start) && path.ends_with("/text") => Some(t.clone()),
        _ => None,
    };
    let all: Vec<String> = screen(s).iter().filter_map(of).collect();
    all.join(" ")
}

#[test]
fn every_button_that_can_be_grey_has_a_flag() {
    let mut all: Vec<&str> = switched(&LAYOUT).collect();
    all.sort_unstable();
    assert_eq!(all.len(), 19);
    let got = flags(&demo());
    assert_eq!(got.keys().map(String::as_str).collect::<Vec<_>>(), all);
    // Check part and Settings work in every design, so they have none.
    assert!(!got.contains_key("rate") && !got.contains_key("settings"));
}

#[test]
fn the_step_buttons_are_on_where_a_press_does_something() {
    let mut s = demo();
    let n = s.model.steps.as_ref().expect("steps").list.len();
    let mut one_way = 0;
    for at in 0..n {
        s.model.steps.as_mut().expect("steps").at = at;
        for entry in [BACK, NEXT, WHY, OTHER] {
            let works = s.model.steps.clone().expect("steps").press(entry).is_ok();
            assert_eq!(is_on(&s, entry), works, "step {at}: {entry}");
        }
        let steps = s.model.steps.as_ref().expect("steps");
        assert_eq!(is_on(&s, FIX), steps.way().is_some(), "step {at}");
        // Each grey button has its reason in the tab.
        let ways = steps.now().expect("step").ways.len();
        let said = text(&s, "step");
        assert_eq!(said.contains("There is no second way"), ways == 1, "{said}");
        assert!(said.contains(&format!("Step {} of {n}", at + 1)), "{said}");
        if ways == 0 {
            assert!(said.contains("No button "), "{said}");
        }
        one_way += usize::from(ways == 1);
    }
    assert!(one_way > 0, "the demo part has a step with one way");
}

#[test]
fn a_clean_part_has_only_the_make_it_page() {
    let got = flags(&saved("clean", 1));
    let on: Vec<&String> = got.iter().filter(|(_, on)| **on).map(|(e, _)| e).collect();
    assert_eq!(on, ["make-it-ask"]);
}

#[test]
fn a_row_turns_on_the_fixes_that_can_take_it() {
    let mut s = demo();
    assert!(is_on(&s, "fix-all") && is_on(&s, "show-all"));
    for entry in ["fix-row", "fix-like", "fix-relieve-side", "fix-shorten"] {
        assert!(!is_on(&s, entry), "{entry} without a chosen row");
    }
    assert!(text(&s, "findings").contains("Click a finding to see its fix."));
    let rows: Vec<(String, String)> = s
        .model
        .rules
        .iter()
        .map(|r| (r.rule_id.clone(), r.id.clone()))
        .collect();
    for (rule, row) in rows {
        s.chosen = Some(row);
        let corner = rule == FIXABLE;
        assert_eq!(is_on(&s, "fix-row"), corner, "{rule}");
        assert_eq!(is_on(&s, "fix-like"), corner, "{rule}");
        let said = text(&s, "findings");
        let holes = switched(&LAYOUT)
            .filter(|e| e.starts_with("fix-"))
            .filter(|e| !["fix-row", "fix-like", "fix-all"].contains(e))
            .filter(|e| is_on(&s, e))
            .count();
        // A row that no button can fix says so, or what to change by hand.
        if !corner {
            let press = said.contains("press one of its fix buttons");
            assert_eq!(press, holes > 0, "{rule}: {said}");
            let not = said.contains("No button ") || said.contains("has no automatic fix");
            assert_eq!(not, holes == 0, "{rule}: {said}");
        }
    }
}

/// The round and the hole fixes take one body; a corner relief takes several.
#[test]
fn several_bodies_turn_the_round_off_and_say_why() {
    let mut s = saved("machinability_demo", 2);
    assert!(!is_on(&s, "fix-all"));
    let why = "need a design with one body; this one has 2.";
    assert!(text(&s, "findings").contains(why));
    let rule = s.model.rules.iter().find(|r| r.rule_id == FIXABLE);
    s.chosen = Some(rule.expect("sharp corners").id.clone());
    assert!(!is_on(&s, "fix-row") && !is_on(&s, "fix-like"));
    let relief = is_on(&s, "fix-relieve-diagonal") || is_on(&s, "fix-relieve-side");
    let one = {
        let mut one = demo();
        one.chosen = one
            .model
            .rules
            .iter()
            .find(|r| r.rule_id == FIXABLE)
            .map(|r| r.id.clone());
        is_on(&one, "fix-relieve-diagonal") || is_on(&one, "fix-relieve-side")
    };
    assert_eq!(relief, one);
    let said = text(&s, "findings");
    assert!(
        said.contains(why) && !said.contains("Fix chosen rounds"),
        "{said}"
    );
}

/// A corner whose walls are too narrow: no button rounds it, and the text has the reason.
#[test]
fn a_corner_that_is_too_narrow_is_not_offered() {
    let mut s = demo();
    let on = s.model.on.as_mut().expect("on");
    on.round
        .iter_mut()
        .for_each(|r| r.why = Some("the wall is narrow".into()));
    let said = text(&s, "findings");
    assert!(
        said.contains("No button rounds a corner here: the wall is narrow."),
        "{said}"
    );
    assert!(!is_on(&s, "fix-all"));
}

#[test]
fn a_part_with_many_faces_gets_no_page_and_the_tab_says_why() {
    let mut s = demo();
    assert!(is_on(&s, "make-it-ask"));
    let why = machinability_plugin::make_it::few(1000).expect_err("too many");
    s.model.on.as_mut().expect("on").no_page = Some(why.clone());
    assert!(!is_on(&s, "make-it-ask"));
    assert_eq!(text(&s, "make"), why);
}

/// The listener writes the flags of a design that changed, and of the rated one when it is back.
#[test]
fn a_changed_design_turns_the_fixes_off_and_an_undo_brings_them_back() {
    let s = demo();
    let before = flags(&s);
    let apply = |design| {
        let mut now = before.clone();
        for (p, cell) in on::changed(Some(&on::record(&s)), design) {
            let Cell::Flag(on) = cell else { panic!("{p}") };
            now.insert(p.trim_start_matches("/on/").to_string(), on);
        }
        now
    };
    assert_eq!(apply(Design::Rated), before);
    let changed = apply(Design::Changed);
    assert!(before[FIX] && !changed[FIX] && !changed["fix-all"]);
    assert!(changed[NEXT] && changed[WHY] && changed["show-all"]);
    let other = apply(Design::Other);
    let on: Vec<&String> = other
        .iter()
        .filter(|(_, on)| **on)
        .map(|(e, _)| e)
        .collect();
    assert_eq!(on, ["make-it-ask"]);
    // A click on the kept panel of a design that changed draws the same.
    let mut old = s.clone();
    old.model.steps.as_mut().expect("steps").old = true;
    assert_eq!(flags(&old), changed);
    assert_eq!(on::record(&old), on::record(&s));
    // Nothing was ever drawn: only the page can be asked for.
    let first = on::changed(Some(""), Design::Other);
    assert_eq!(first, [(path("make-it-ask"), Cell::Flag(true))]);
}

/// A panel of a version before the grey buttons left no record: there every button was on.
#[test]
fn without_a_record_the_buttons_of_the_rated_design_stay_on() {
    let all = |design| -> BTreeMap<String, bool> {
        let cells = on::changed(None, design).into_iter();
        let flag = |(p, cell)| match cell {
            Cell::Flag(on) => (p, on),
            _ => panic!("{p}"),
        };
        cells.map(flag).collect()
    };
    let rated = all(Design::Rated);
    assert!(rated.len() > 10 && rated.values().all(|on| *on));
    let changed = all(Design::Changed);
    assert_eq!(changed.len(), rated.len());
    assert!(!changed[&path("fix-all")] && changed[&path("show-all")]);
}

#[test]
fn the_listeners_reply_says_what_the_design_is() {
    for (reply, want) in [
        (json!({"rated": true, "stale": false}), Some(Design::Rated)),
        (json!({"rated": true, "stale": true}), Some(Design::Changed)),
        (
            json!({"rated": true, "state": "other_design"}),
            Some(Design::Other),
        ),
        (
            json!({"rated": false, "state": "not_rated"}),
            Some(Design::Other),
        ),
        (json!({"rated": false}), None),
    ] {
        assert_eq!(listen::design(&reply), want, "{reply}");
    }
}

/// A panel that a version before the grey buttons kept: a press there says what it cannot do.
#[test]
fn a_panel_of_an_older_version_keeps_its_buttons() {
    let mut json = serde_json::to_value(demo()).expect("json");
    json["model"].as_object_mut().expect("model").remove("on");
    let old: Saved = serde_json::from_value(json).expect("saved");
    assert!(is_on(&old, "fix-row") && is_on(&old, "fix-all") && is_on(&old, "make-it-ask"));
}
