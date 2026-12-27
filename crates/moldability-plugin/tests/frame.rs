//! Where a part in a moved or turned component is placed (CamCraftLabs#1382). The real host runs the
//! fixes and Make mold on one in package-tests/fix-*-moved.json and make-mold-moved.json.

use moldability_plugin::frame::{Frame, Place, bounds, export_in_place, of_body};
use serde_json::{Value, json};

/// A quarter turn about Z and then 100 mm in X, column by column: (x, y, z) goes to
/// (100 - y, x, z). It is the placement of data/mold/check-part/scripts/in-moved-component.json.
fn turned() -> Value {
    json!([[0, 1, 0, 0], [-1, 0, 0, 0], [0, 0, 1, 0], [100, 0, 0, 1]])
}

fn shifted(x: f64) -> Value {
    json!([[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [x, 0, 0, 1]])
}

/// The part `Block` in component 2, which is in component 1.
fn list(outer: Value, inner: Value, pending: Value) -> Value {
    json!({"components": [
        {"id": 0, "parent": null, "bodies": ["Loose"], "occurrences": []},
        {"id": 1, "parent": 0, "bodies": [], "occurrences": [
            {"id": 11, "parent": 0, "transform": outer}]},
        {"id": 2, "parent": 1, "bodies": ["Block"], "occurrences": [
            {"id": 21, "parent": 1, "transform": inner}, {"id": 22, "parent": 1, "transform": shifted(500.0)}]}
    ], "pending_moves": pending})
}

fn moved(outer: Value, inner: Value) -> Frame {
    match of_body(&list(outer, inner, json!([])), "Block") {
        Place::Moved(frame) => frame,
        other => panic!("not moved: {other:?}"),
    }
}

/// The point `p` of the design is `own` in the component, and back.
fn same_point(frame: &Frame, p: [f64; 3], own: [f64; 3]) {
    assert_eq!(frame.exact_in(p), own);
    assert_eq!(frame.out(own), p);
}

#[test]
fn the_list_says_where_a_part_is() {
    let still = list(Value::Null, Value::Null, json!([]));
    assert_eq!(of_body(&still, "Block"), Place::Unmoved);
    assert_eq!(of_body(&still, "Loose"), Place::Unmoved, "in the design");
    // The point (100, 60, 5) of the design is (60, 0, 5) in the turned component.
    let one = moved(turned(), Value::Null);
    assert_eq!(one, moved(Value::Null, turned()));
    same_point(&one, [100.0, 60.0, 5.0], [60.0, 0.0, 5.0]);
    // Two placements in each other: the inner move is along the turned X, the design's Y.
    let both = moved(turned(), shifted(10.0));
    same_point(&both, [100.0, 70.0, 5.0], [60.0, 0.0, 5.0]);
    let other_way = moved(shifted(10.0), turned());
    same_point(&other_way, [110.0, 60.0, 5.0], [60.0, 0.0, 5.0]);
}

#[test]
fn a_place_that_the_list_does_not_say_is_unknown() {
    let none = Value::Null;
    for (list, name, case) in [
        (
            list(none.clone(), none.clone(), json!([11])),
            "Block",
            "pending outside",
        ),
        (
            list(none.clone(), none.clone(), json!([21])),
            "Block",
            "pending",
        ),
        (
            list(none.clone(), none.clone(), json!([])),
            "Block (Part:2)",
            "a copy",
        ),
        (
            list(
                none.clone(),
                json!([[2, 0, 0, 0], [0, 2, 0, 0], [0, 0, 2, 0], [0, 0, 0, 1]]),
                json!([]),
            ),
            "Block",
            "not rigid",
        ),
        (list(none, json!([1, 2]), json!([])), "Block", "no matrix"),
        (json!({}), "Block", "no list"),
    ] {
        assert_eq!(of_body(&list, name), Place::Unknown, "{case}");
    }
    // A move of a copy says nothing about the first placement.
    let second = list(Value::Null, Value::Null, json!([22]));
    assert_eq!(of_body(&second, "Block"), Place::Unmoved);
}

#[test]
fn the_box_of_the_part_is_read_by_its_name() {
    let reply = json!({"bodies": [
        {"name": "Fixture: jaw", "bbox": {"min": [9, 9, 9], "max": [10, 10, 10]}},
        {"name": "Block", "bbox": {"min": [0.0, 0.0, 0.0], "max": [1.0, 2.0, 3.0]}}]});
    assert_eq!(bounds(&reply, "Block"), Some([[0.0; 3], [1.0, 2.0, 3.0]]));
    assert_eq!(bounds(&reply, "Nobody"), None);
}

/// With the bodies alone, SolidCraft 0.74.0 writes an assembly, and the part is read at its old place
/// (CamCraftLabs#1338).
#[test]
fn an_export_of_named_bodies_asks_for_the_flat_file() {
    assert_eq!(
        export_in_place(&["Block".into()], "grant:work/part.step"),
        json!({"bodies": ["Block"], "path": "grant:work/part.step", "persistent_face_names": true})
    );
}
