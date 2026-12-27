//! A design with copies of its part (CamCraftLabs#1382): the check reads the part once, says which
//! copies it left out, and offers no fix, because the fixes and Make mold take one body. The real
//! host runs it in package-tests/check-copy-design.json and check-copy-above.json.

use moldability_plugin::{Checked, check_within, options};
use serde_json::json;

fn checked(copies: usize) -> Checked {
    let path = format!(
        "{}/../../data/mold/solidcraft/draft.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(path).expect("STEP file");
    let settings = options::settings(&json!({})).expect("settings");
    let bodies = ["Clip".to_string()];
    let copies: Vec<String> = (0..copies)
        .map(|n| format!("Clip (Part:{})", n + 2))
        .collect();
    check_within(&step, &settings, &[], (&bodies, &copies), &[], None).expect("a check")
}

#[test]
fn the_reply_and_the_panel_name_the_copies_left_out() {
    let alone = checked(0);
    assert_eq!(alone.reply["bodies_left_out"], json!([]));
    assert!(!alone.panel.details.join(" ").contains("Copies not checked"));

    let two = checked(1);
    assert_eq!(two.reply["bodies_left_out"], json!(["Clip (Part:2)"]));
    let details = two.panel.details.join(" ");
    let says =
        "Copies not checked: 1 (Clip (Part:2)). Each is the same part as one that was checked.";
    assert!(details.contains(says), "{details}");
    // The part is the same, so its findings are.
    assert_eq!(two.reply["findings"], alone.reply["findings"]);

    // Many copies: the reply has them all, the panel names the first ones.
    let many = checked(12);
    let left_out = many.reply["bodies_left_out"].as_array().expect("names");
    assert_eq!(left_out.len(), 12);
    let details = many.panel.details.join(" ");
    assert!(
        details.contains("Copies not checked: 12 (Clip"),
        "{details}"
    );
    assert!(details.contains("Clip (Part:6), ...)"), "{details}");
    assert!(!details.contains("Part:7"), "{details}");
}

#[test]
fn a_design_with_a_copy_offers_no_fix_that_would_refuse() {
    let text = |c: &Checked| format!("{:?}", c.cells());
    let one_body = "one body";
    assert!(!text(&checked(0)).contains(one_body));
    assert!(text(&checked(1)).contains(one_body));
}
