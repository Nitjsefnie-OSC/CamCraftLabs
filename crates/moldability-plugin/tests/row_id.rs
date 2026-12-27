//! From a finding to its body (CamCraftLabs#1382): a row names its bodies, so a click and the step
//! that the tab Fix shows select the faces of the finding's own body, wherever the copies of a
//! component stand in the design's list. The real host runs it in
//! sequence-tests/copies-around-another-part.json.

use machinability_plugin::faces::centroid;
use moldability_plugin::in_place::own_and_copies;
use moldability_plugin::report::{NONE_ROW, parse_row};
use moldability_plugin::{Checked, check_within, options, row_id, select_params};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| n.to_string()).collect()
}

fn faces(list: &[(&str, usize)]) -> Vec<(String, usize)> {
    list.iter().map(|(b, i)| (b.to_string(), *i)).collect()
}

#[test]
fn a_row_id_names_its_finding_and_the_faces_of_each_body() {
    let both = faces(&[("A", 4), ("B", 7), ("A", 12)]);
    assert_eq!(row_id::show("3", &both), "3|A.4.12,B.7");
    let together = faces(&[("A", 4), ("A", 12), ("B", 7)]);
    assert_eq!(parse_row("3|A.4.12,B.7").unwrap(), together);
    assert_eq!(parse_row("3|A.4|2").unwrap(), faces(&[("A", 4)]));
    assert_eq!(parse_row("3|").unwrap(), vec![]);
    for bad in [
        "x",
        "3",
        "a|A.4",
        "3|A-4",
        "3|A",
        "3|.4",
        "3|A.",
        "3|A.4,",
        "3|A.4|x",
        "3|A.4|1|2",
        "3|A%.4",
        "3|A%41.4",
        NONE_ROW,
    ] {
        assert!(parse_row(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_body_may_have_any_name() {
    for name in [
        "Clip (Part:2)",
        "a.b,c|d%e",
        "%2E",
        "1",
        "0.4",
        "Gehäuse",
        "外壳",
        " ",
    ] {
        let picks = faces(&[(name, 0), (name, 31), ("Other", 2)]);
        let row = row_id::show("12", &picks);
        assert_eq!(parse_row(&row).as_ref(), Ok(&picks), "{row}");
        assert_eq!(parse_row(&format!("{row}|3")).as_ref(), Ok(&picks), "{row}");
        assert_eq!(row.split('|').next(), Some("12"), "{row}");
    }
}

#[test]
fn a_row_selects_by_name_and_refuses_a_body_that_is_gone() {
    let sel = select_params("2|A.4,B.7|1", &names(&["A", "A (Part:2)", "B"])).unwrap();
    let last = json!({"type": "face", "body": "B", "index": 7});
    assert_eq!(sel["items"][1], last);
    // The last one is a row of a version that numbered the bodies.
    for old in ["2|C.1", "2|A.4,C.1", "2|0.4"] {
        let gone = select_params(old, &names(&["A", "B"])).unwrap_err();
        assert!(gone.contains("check it again"), "{old}: {gone}");
    }
    let unnamed = select_params("2|", &names(&["A"])).unwrap_err();
    assert!(
        unnamed.contains("none of this finding's faces"),
        "{unnamed}"
    );
}

/// `component.list` of a design with the bodies `A` and `B`, each in a component that is moved and
/// placed several times; with `nested`, A's stands in a component that is moved and placed twice.
fn components(nested: bool) -> Value {
    let moved = json!([
        0.0, -1.0, 0.0, 100.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0
    ]);
    let placed = |id: u64, parent: u64| json!({"id": id, "parent": parent, "transform": moved});
    let holder = if nested { 3 } else { 0 };
    let a = [placed(10, holder), placed(11, holder)];
    let b = [placed(20, 0), placed(21, 0)];
    let h = [placed(30, 0), placed(31, 0)];
    let list = json!([
        {"id": 3, "name": "Holder", "bodies": [], "occurrences": h},
        {"id": 1, "name": "PartA", "bodies": ["A"], "occurrences": a},
        {"id": 2, "name": "PartB", "bodies": ["B"], "occurrences": b},
    ]);
    json!({"components": list, "pending_moves": []})
}

/// The check of a part whose faces belong to the bodies `own` in turn, and the `model.faces` reply
/// of each body. No face number of one body is one of another body's.
fn checked(own: &[String], copies: &[String]) -> (Checked, Vec<Value>) {
    let path = format!(
        "{}/../../data/mold/solidcraft/draft.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(path).expect("STEP file");
    let brep = machinability_web::step::read(&step).expect("a part");
    let mut lists = vec![Vec::new(); own.len()];
    for (k, f) in brep.faces.iter().enumerate() {
        let of = k % own.len();
        let index = 100 * (of + 1) + k;
        let name = format!("F{index}");
        lists[of].push(json!({
            "index": index, "name": name, "surface_type": f.kind, "area": f.area,
            "centroid": centroid(f), "plane_normal": f.normal,
        }));
    }
    let replies: Vec<Value> = lists.into_iter().map(|f| json!({ "faces": f })).collect();
    let settings = options::settings(&json!({})).expect("settings");
    let c = check_within(&step, &settings, &[], (own, copies), &replies, None).expect("a check");
    (c, replies)
}

/// Each row that the panel can select, from every table, step and reply of the check.
fn rows(c: &Checked) -> Vec<String> {
    let mut out: Vec<String> = c.rows.iter().map(|r| r.id.clone()).collect();
    out.extend(c.hint_rows.iter().map(|r| r.id.clone()));
    out.extend(c.panel.steps.list.iter().map(|s| s.row.clone()));
    out.extend(c.panel.overview.iter().map(|e| e.line.id.clone()));
    out.extend(c.panel.findings.iter().map(|(id, _)| id.clone()));
    out.extend(c.panel.hints.iter().map(|(id, _)| id.clone()));
    out.retain(|r| parse_row(r).is_ok_and(|p| !p.is_empty()));
    out
}

#[test]
fn each_row_selects_its_own_body_wherever_the_copies_stand() {
    let designs: [&[&str]; 8] = [
        &["A", "B"],
        &["A (PartA:2)", "A", "B"],
        &["A", "A (PartA:2)", "B"],
        &["A", "B", "A (PartA:2)"],
        &["A", "A (PartA:2)", "A (PartA:3)", "B", "B (PartB:2)"],
        &["B (PartB:2)", "A (PartA:2)", "B", "A (PartA:3)", "A"],
        &["A@occ[31,10]", "A", "A@occ[31,11]", "B@occ[21]", "B"],
        // The user's own name with the marks of a row id, and no copy: nothing is left out.
        &["A", "B", "A.1,B|2"],
    ];
    for design in designs {
        for nested in [false, true] {
            let all = names(design);
            let (own, copies) = own_and_copies(&components(nested), all.clone());
            assert_eq!(own.len(), 2, "{design:?}");
            let (c, replies) = checked(&own, &copies);
            let mut seen = BTreeSet::new();
            for row in rows(&c) {
                let sel = select_params(&row, &all).expect("select");
                for item in sel["items"].as_array().expect("items") {
                    let body = item["body"].as_str().expect("a body").to_string();
                    let at = own.iter().position(|b| *b == body);
                    let at = at.unwrap_or_else(|| panic!("{design:?}: {row} selects {body}"));
                    let listed = replies[at]["faces"].as_array().expect("faces");
                    let known = listed.iter().any(|f| f["index"] == item["index"]);
                    assert!(known, "{design:?}: {row}: {body} has no such face");
                    seen.insert(body);
                }
            }
            assert_eq!(seen.len(), 2, "{design:?}: findings on both bodies");
        }
    }
}
