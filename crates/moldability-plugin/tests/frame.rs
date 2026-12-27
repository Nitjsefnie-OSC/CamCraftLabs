//! Commands on a part in a moved or turned component (CamCraftLabs#1382): where the part is placed,
//! the points in the component's coordinates, and how a probe finds out which ones SolidCraft takes.
//! The real host runs the fixes in package-tests/fix-*-moved.json.

use moldability_plugin::frame::{Frame, Place, Probe, bounds, in_component, of_body};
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

fn origin(frame: &Frame, p: [f64; 3]) -> Value {
    in_component("solid.scale", &json!({"origin": p, "factor": 1.01}), frame)["origin"].clone()
}

#[test]
fn the_list_says_where_a_part_is() {
    let still = list(Value::Null, Value::Null, json!([]));
    assert_eq!(of_body(&still, "Block"), Place::Unmoved);
    assert_eq!(of_body(&still, "Loose"), Place::Unmoved, "in the design");
    // The point (100, 60, 5) of the design is (60, 0, 5) in the turned component.
    let one = moved(turned(), Value::Null);
    assert_eq!(one, moved(Value::Null, turned()));
    assert_eq!(origin(&one, [100.0, 60.0, 5.0]), json!([60.0, 0.0, 5.0]));
    // Two placements in each other: the inner move is along the turned X, the design's Y.
    let both = moved(turned(), shifted(10.0));
    assert_eq!(origin(&both, [100.0, 70.0, 5.0]), json!([60.0, 0.0, 5.0]));
    let other_way = moved(shifted(10.0), turned());
    assert_eq!(
        origin(&other_way, [110.0, 60.0, 5.0]),
        json!([60.0, 0.0, 5.0])
    );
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
fn the_points_and_directions_of_each_command_go_into_the_component() {
    let frame = moved(turned(), Value::Null);
    let draft = json!({"faces": [[80.0, 10.0, 6.667], [100.0, 30.0, 6.667]], "angle": "1 deg",
        "neutral": {"origin": [100.0, 0.0, 2.0], "normal": [0.0, 0.0, 1.0]}, "pull": [1.0, 0.0, 0.0]});
    assert_eq!(
        in_component("solid.draft", &draft, &frame),
        json!({"faces": [[10.0, 20.0, 6.667], [30.0, 0.0, 6.667]], "angle": "1 deg",
            "neutral": {"origin": [0.0, 0.0, 2.0], "normal": [0.0, 0.0, 1.0]}, "pull": [0.0, -1.0, 0.0]})
    );
    let fillet = json!({"edges": [[82.0, 28.0, 11.0]], "radius": 0.5});
    assert_eq!(
        in_component("solid.fillet", &fillet, &frame),
        json!({"edges": [[28.0, 18.0, 11.0]], "radius": 0.5})
    );
    // The commands that make the mold itself stay in the design.
    let block = json!({"corner": [80.0, 0.0, 0.0], "length": 10.0});
    assert_eq!(in_component("solid.box", &block, &frame), block);
}

/// The box after a scale by 1.5 about the point `fixed` of the design.
fn scaled(before: [[f64; 3]; 2], fixed: [f64; 3]) -> [[f64; 3]; 2] {
    before.map(|p| [0, 1, 2].map(|k| fixed[k] + 1.5 * (p[k] - fixed[k])))
}

#[test]
fn the_probe_tells_the_two_coordinates_apart() {
    let half = json!([[-1, 0, 0, 0], [0, -1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]);
    // Turned over in its place: the middle of the part is the same point in both coordinates.
    let over = json!([[-1, 0, 0, 0], [0, -1, 0, 0], [0, 0, 1, 0], [200, 0, 0, 1]]);
    let part = [[80.0, -30.0, 0.0], [120.0, 30.0, 20.0]];
    for (transform, case) in [
        (turned(), "turned and moved"),
        (shifted(0.05), "moved a little"),
        (half, "half a turn about the origin"),
        (over, "turned over in its place"),
    ] {
        let frame = moved(transform, Value::Null);
        let probe = Probe::new(&frame, part);
        let params = probe.params("Block");
        assert_eq!(params["bodies"], json!(["Block"]));
        let at: [f64; 3] = serde_json::from_value(params["origin"].clone()).expect("a point");
        assert!(probe.took_the_design(scaled(part, at)), "{case}");
        // The component's point `at` is where the design has the point that maps to it.
        let out = |p: [f64; 3]| {
            let zero: [f64; 3] = serde_json::from_value(origin(&frame, [0.0; 3])).expect("a point");
            let axis = |k: usize| -> [f64; 3] {
                let mut e = [0.0; 3];
                e[k] = 1.0;
                serde_json::from_value(origin(&frame, e)).expect("a point")
            };
            let q = [0, 1, 2].map(|i| p[i] - zero[i]);
            [0, 1, 2].map(|k| (0..3).map(|i| (axis(k)[i] - zero[i]) * q[i]).sum::<f64>())
        };
        assert!(!probe.took_the_design(scaled(part, out(at))), "{case}");
    }
}

#[test]
fn the_box_of_the_part_is_read_by_its_name() {
    let reply = json!({"bodies": [
        {"name": "Fixture: jaw", "bbox": {"min": [9, 9, 9], "max": [10, 10, 10]}},
        {"name": "Block", "bbox": {"min": [0.0, 0.0, 0.0], "max": [1.0, 2.0, 3.0]}}]});
    assert_eq!(bounds(&reply, "Block"), Some([[0.0; 3], [1.0, 2.0, 3.0]]));
    assert_eq!(bounds(&reply, "Nobody"), None);
}
