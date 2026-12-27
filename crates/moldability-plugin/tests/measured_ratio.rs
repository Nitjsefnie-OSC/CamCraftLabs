//! The panel's field for the ratio of a test shot (CamCraftLabs#1471) reaches MOLD-FLOW of Make mold.
//! Provenance: our own tests.

use moldability_plugin::{make_mold, options};
use serde_json::{Value, json};

/// The MOLD-FLOW texts of Make mold on the part `clean` with the dialog's `measured_ratio`.
fn flow(ratio: Value) -> String {
    let values = json!({"machine": "tormach", "material": "pp", "measured_ratio": ratio});
    let s = options::settings(&values).expect("settings");
    let step = format!(
        "{}/../../data/mold/solidcraft/clean.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(step).expect("the part");
    let machine = options::machine(&values);
    let p = make_mold::plan(&step, &s, machine, None, &["clean".to_string()], &[]).expect("a mold");
    let found = p.made.report.findings.iter();
    found
        .filter(|f| f.rule_id == "MOLD-FLOW")
        .map(|f| f.what.clone())
        .collect()
}

#[test]
fn a_measured_ratio_takes_the_place_of_the_production_limit() {
    let low = flow(json!(5));
    assert!(
        low.contains("above the 5:1") && low.contains("measured"),
        "{low}"
    );
    let high = flow(json!(500));
    assert!(high.contains("within the 500:1"), "{high}");
}

#[test]
fn zero_is_not_measured_and_other_numbers_are_refused_or_kept() {
    let none = flow(json!(0));
    assert!(!none.is_empty() && !none.contains("measured"), "{none}");
    let given = |x: Value| options::settings(&json!({"measured_ratio": x})).expect("settings");
    assert_eq!(given(json!(60)).measured_ratio, Some(60.0));
    assert_eq!(given(Value::Null).measured_ratio, None);
}
