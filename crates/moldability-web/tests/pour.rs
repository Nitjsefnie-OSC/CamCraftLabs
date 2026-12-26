//! The advice for the pour in the page's answer (CamCraftLabs#1406, part B). Provenance: our own tests.

use moldability_web::check_json;
use serde_json::{Value, json};
use std::path::PathBuf;

#[test]
fn a_casting_has_the_advice_and_a_molding_has_none() {
    let part = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/mold/parts/boss.step");
    let bytes = std::fs::read(part).expect("boss");
    let pour = |process: &str, material: &str| -> Value {
        let options = json!({ "process": process, "material": material }).to_string();
        let r: Value =
            serde_json::from_str(&check_json("boss.step", &bytes, &options)).expect("json");
        assert_eq!(r["ok"], true, "{}", r["error"]);
        r["pour"].clone()
    };
    let sand = pour("gravity-sand", "aluminium-a356");
    assert_eq!(sand["steps"][0]["safety"], true);
    assert!(sand["steps"][0]["sources"][0]["url"].is_string());
    assert!(pour("gravity-permanent", "aluminium-a356")["steps"].is_array());
    assert!(pour("injection", "pp").is_null());
}
