//! Which bodies of a design are copies (CamCraftLabs#1446): the export of a rating names each part once.
//! The real host runs it in sequence-tests/copy-beside.json.

use machinability_plugin::copies::own_and_copies;
use serde_json::json;

#[test]
fn a_part_that_is_placed_twice_is_named_once() {
    let list = json!({"components": [
        {"id": 0, "parent": null, "bodies": ["Plate"], "occurrences": []},
        {"id": 4, "parent": 0, "bodies": ["Clip"], "occurrences": [
            {"id": 41, "parent": 0}, {"id": 42, "parent": 0}]}
    ], "pending_moves": []});
    let names = |all: &[&str]| all.iter().map(ToString::to_string).collect::<Vec<_>>();
    let all = names(&["Clip", "Clip (Part:2)", "Plate"]);
    let split = (names(&["Clip", "Plate"]), names(&["Clip (Part:2)"]));
    assert_eq!(own_and_copies(&list, all.clone()), split);
    // A list that names none of them takes no body for a copy: all are rated.
    assert_eq!(own_and_copies(&json!({}), all.clone()), (all, Vec::new()));
}
