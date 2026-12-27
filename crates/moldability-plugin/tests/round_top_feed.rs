//! The way of the feed under a top with rounded edges (review of CamCraftLabs#1427): the metal only
//! gets narrower up to such a top, so it is no neck that cuts a feeder on it off.
//! Provenance: our own test parts.

use serde_json::json;

#[test]
fn a_rounded_top_edge_is_no_neck() {
    let mut told = 0;
    for part in ["boss_r10_h5_f1p5_t30", "boss_r12_h5_f1p5_t30"] {
        let p = format!(
            "{}/../../data/mold/round-tops/{part}.step",
            env!("CARGO_MANIFEST_DIR")
        );
        let step = std::fs::read_to_string(&p).expect(part);
        let values = json!({"process": "gravity-sand", "material": "aluminium-a356"});
        let s = moldability_plugin::options::settings(&values).expect("settings");
        let c = moldability_plugin::check(&step, &s, &["Box".to_string()], &[]).expect("check");
        for f in &c.check.report.findings {
            let why = &f.why.text;
            assert!(!why.contains("cuts the thick"), "{part}: {why}");
            told += usize::from(why.contains("never gets thinner"));
        }
    }
    assert!(told > 0, "no finding tells the way of the feed");
}
