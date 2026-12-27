//! A part in a moved or turned component (CamCraftLabs#1446) is rated in its own axes, and its faces,
//! points, jaws and cuts are where it stands in the design. The real host runs it in
//! sequence-tests/moved-component*.json and package-tests/fix-moved-*.json.

use machinability::Settings;
use machinability::brep::Brep;
use machinability::geom::{V, len, sub};
use machinability_plugin::faces::centroid;
use machinability_plugin::fixmore::{self, Which};
use machinability_plugin::placed::{Export, Part, export};
use machinability_plugin::{Rated, rate_part};
use serde_json::{Value, json};
use std::convert::Infallible;

fn brep(name: &str) -> Brep {
    let p = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    machinability_web::step::read(&std::fs::read_to_string(p).expect("file")).expect("read")
}

/// A turn by `deg` about X and then a move by (100, 0, 50), as `component.list` gives it.
fn about_x(deg: f64) -> Value {
    let (s, c) = deg.to_radians().sin_cos();
    json!([[1, 0, 0, 0], [0, c, s, 0], [0, -s, c, 0], [100, 0, 50, 1]])
}

/// Bodies in components of their own, each with its placement.
fn list(parts: &[(&str, Value)], pending: &[u64]) -> Value {
    let mut all = vec![json!({"id": 0, "parent": null, "bodies": [], "occurrences": []})];
    for (i, (body, transform)) in parts.iter().enumerate() {
        let id = i as u64 + 1;
        all.push(json!({"id": id, "parent": 0, "bodies": [body],
            "occurrences": [{"id": 10 * id, "parent": 0, "transform": transform}]}));
    }
    json!({"components": all, "pending_moves": pending})
}

fn names(all: &[&str]) -> Vec<String> {
    all.iter().map(ToString::to_string).collect()
}

/// The reply of `model.faces` for the faces `of` of the shape where it stands in the design.
fn model_faces(b: &Brep, of: std::ops::Range<usize>) -> Value {
    let faces: Vec<Value> = b.faces[of]
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let plane = (f.kind == "plane").then_some(f.normal);
            json!({"index": i, "name": format!("F{i}"), "surface_type": f.kind, "area": f.area,
                "centroid": centroid(f), "plane_normal": plane, "cylinder": {"radius": f.radius}})
        })
        .collect();
    json!({ "faces": faces })
}

fn points(r: &Rated) -> Vec<V> {
    let found = r.reply["findings"].as_array().expect("findings");
    let at = |f: &Value| serde_json::from_value(f["at"].clone()).expect("at");
    found.iter().map(at).collect()
}

fn near(a: &[V], b: &[V]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| len(sub(*a, *b)) < 1e-6)
}

fn rate(part: Part, faces: &Value, body: &str) -> Rated {
    let s = Settings::default();
    rate_part(part, &s, &names(&[body]), std::slice::from_ref(faces), None).expect("rate")
}

#[test]
fn a_turn_of_the_component_does_not_change_the_rating() {
    let own = names(&["Part"]);
    for name in ["clean", "sharp_corner", "deep_hole"] {
        let b = brep(name);
        let n = b.faces.len();
        let still = rate(Part::still(b.clone()), &model_faces(&b, 0..n), "Part");
        for deg in [0.0, 30.0, 90.0, 180.0] {
            let case = format!("{name} at {deg}");
            let list = list(&[("Part", about_x(deg))], &[]);
            let whole = Part::whole(b.clone(), &list, &own);
            assert!(whole.moved && whole.known, "{case}");
            let there = whole.in_design();
            let faces = model_faces(&there, 0..n);
            let named = Part::named(there, &list, &own, || -> Result<Value, Infallible> {
                panic!("one turn needs no measurement")
            });
            let want: Vec<V> = points(&still)
                .iter()
                .map(|p| whole.out(Some(0), *p))
                .collect();
            for part in [whole, named.expect("named")] {
                let r = rate(part, &faces, "Part");
                assert_eq!(r.reply["score"], still.reply["score"], "{case}");
                assert_eq!(r.reply["rules"], still.reply["rules"], "{case}");
                assert_eq!(r.reply["faces_named"], n, "{case}");
                assert!(near(&points(&r), &want), "{case}: {:?}", points(&r));
            }
        }
    }
}

/// Two shapes as one, with the faces of `b` after those of `a`.
fn joined(a: &Brep, b: Brep) -> Brep {
    let (mut both, n) = (a.clone(), a.faces.len());
    for mut f in b.faces {
        f.id += n;
        both.faces.push(f);
    }
    for mut e in b.edges {
        e.faces.iter_mut().for_each(|f| *f += n);
        both.edges.push(e);
    }
    both
}

/// The body `name` in a reply of `inspect.measure`.
fn measured(name: &str, b: &Brep, volume: f64) -> Value {
    let (lo, hi) = b.bbox();
    json!({"name": name, "volume_mm3": volume, "bbox": {"min": lo, "max": hi}})
}

fn count(r: &Rated, rule: &str) -> u64 {
    r.reply["rules"][rule].as_u64().unwrap_or(0)
}

/// A plate as it was made, and one in a component that lies on its side, is only higher, or is in the
/// same place turned over: each keeps the findings that it has alone.
#[test]
fn parts_of_two_components_are_each_rated_in_their_own_axes() {
    let one = brep("sharp_corner");
    let n = one.faces.len();
    let on_its_side = json!([[1, 0, 0, 0], [0, 0, 1, 0], [0, -1, 0, 0], [0, 200, 0, 1]]);
    let higher = json!([[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 100, 50, 1]]);
    let turned_over = json!([[1, 0, 0, 0], [0, -1, 0, 0], [0, 0, -1, 0], [0, 0, 5, 1]]);
    for place in [on_its_side, higher, turned_over] {
        let list = list(&[("A", Value::Null), ("B", place.clone())], &[]);
        let second = Part::whole(one.clone(), &list, &names(&["B"])).in_design();
        let sizes = [
            measured("A", &one, one.volume),
            measured("B", &second, one.volume),
        ];
        let both = joined(&one, second);
        let faces = [model_faces(&both, 0..n), model_faces(&both, n..2 * n)];
        let own = names(&["A", "B"]);
        let part = Part::named(both.clone(), &list, &own, || {
            Ok::<_, Infallible>(json!({ "bodies": sizes }))
        })
        .expect("named");
        assert!(part.one_place().is_none());
        for (a, b) in part.in_design().faces.iter().zip(&both.faces) {
            assert!(near(&a.vertices, &b.vertices));
        }
        let r = rate_part(part, &Settings::default(), &own, &faces, None).expect("rate");
        assert_eq!(r.reply["faces_named"], 2 * n, "{place}");
        assert_eq!(r.reply["rules"], json!({"MACH-SHARP-CORNER": 8}), "{place}");
    }
}

/// A body in two lumps, one of them turned with it: no lump has the box of the body.
#[test]
fn each_lump_of_a_body_is_placed_with_it() {
    let one = brep("sharp_corner");
    let n = one.faces.len();
    let place = json!([[1, 0, 0, 0], [0, 0, 1, 0], [0, -1, 0, 0], [0, 0, 300, 1]]);
    let list = list(&[("A", Value::Null), ("B", place)], &[]);
    let mut other = one.clone();
    for v in other.faces.iter_mut().flat_map(|f| &mut f.vertices) {
        v[0] += 90.0;
    }
    for e in &mut other.edges {
        for p in [&mut e.a, &mut e.b, &mut e.mid] {
            p[0] += 90.0;
        }
    }
    for f in &mut other.faces {
        f.origin = f.origin.map(|p| [p[0] + 90.0, p[1], p[2]]);
    }
    let lumps = Part::whole(joined(&one, other), &list, &names(&["B"])).in_design();
    let sizes = [
        measured("A", &one, one.volume),
        measured("B", &lumps, 2.0 * one.volume),
    ];
    let own = names(&["A", "B"]);
    let part = Part::named(joined(&one, lumps), &list, &own, || {
        Ok::<_, Infallible>(json!({ "bodies": sizes }))
    });
    let r = rate_part(part.expect("named"), &Settings::default(), &own, &[], None).expect("rate");
    assert_eq!(r.reply["faces"], 3 * n);
    assert_eq!(
        (count(&r, "MACH-SHARP-CORNER"), count(&r, "MACH-UNDERCUT")),
        (12, 0)
    );
}

#[test]
fn a_move_that_is_not_captured_leaves_the_commands_at_the_captured_place() {
    let list = list(&[("Part", Value::Null), ("Other", Value::Null)], &[10]);
    let (own, both) = (names(&["Part"]), names(&["Part", "Other"]));
    assert_eq!(export(&list, &own, false), Export::Whole);
    assert_eq!(export(&list, &both, false), Export::Whole);
    assert_eq!(export(&list, &own, true), Export::Named);
    assert_eq!(export(&list, &names(&["Other"]), true), Export::Named);
    let part = Part::whole(brep("clean"), &list, &own);
    assert!(part.moved && part.pending && part.known);
    let read = Part::named(brep("clean"), &list, &own, || {
        Ok::<_, Infallible>(json!({}))
    });
    let read = read.expect("named");
    assert!(read.pending && !read.known, "read where it is shown");
    // Without a move the parts are the design as it is.
    let still = self::list(&[("Part", Value::Null), ("Other", Value::Null)], &[]);
    assert_eq!(export(&still, &both, false), Export::Named);
    let still = Part::whole(brep("clean"), &still, &own);
    assert!(!still.moved && !still.pending && still.known);
}

#[test]
fn the_fixes_run_where_the_part_stands() {
    let list = list(&[("Part", about_x(90.0))], &[]);
    let part = Part::whole(brep("deep_hole"), &list, &names(&["Part"]));
    let cut = json!({"radius": 2, "height": 5, "base": [1, 2, 3], "axis": [0, 0, 1],
        "targets": ["Part"]});
    let (command, there) = part.command("solid.cylinder", &cut);
    let v = |k: &str| -> V { serde_json::from_value(there[k].clone()).expect("point") };
    assert_eq!(command, "solid.cylinder");
    assert!(near(
        &[v("base"), v("axis")],
        &[[101.0, -3.0, 52.0], [0.0, -1.0, 0.0]]
    ));
    assert_eq!(
        (&there["targets"], &there["radius"]),
        (&cut["targets"], &cut["radius"])
    );
    // The recorded offset has its points in the component, on every SolidCraft.
    let wall = json!({"faces": [[2, 0, 3]], "distance": -0.25, "body": "Part"});
    let (command, added) = part.command("solid.offset_face", &wall);
    assert_eq!(command, "timeline.add");
    assert_eq!(
        added,
        json!({"feature": {"type": "offset_face", "faces": [[2, 0, 3]],
            "distance": "-0.25mm", "body": "Part"}})
    );
    let still = Part::still(brep("deep_hole"));
    for (name, params) in [("solid.offset_face", &wall), ("solid.cylinder", &cut)] {
        let (command, same) = still.command(name, params);
        assert_eq!(command, name);
        assert_eq!(same["faces"], params["faces"]);
        assert_eq!(same["distance"], params["distance"]);
    }
    // `near` is a point of the design.
    let s = Settings::default();
    let a = machinability::analyze("part", &part.brep, &s).expect("analyze");
    let rule = [a.report.findings[0].rule_id.as_str()];
    let at = part.out(None, a.marks[0].at);
    assert_eq!(
        fixmore::number_in(&a, &part, &Which::Near(at), &rule),
        Ok(1)
    );
    let far = part.out(None, [500.0; 3]);
    assert!(fixmore::number_in(&a, &part, &Which::Near(far), &rule).is_err());
}

#[test]
fn the_jaws_go_with_the_part() {
    use machinability::jaws::{JawType, Sizes};
    use machinability::jaws_script::commands;
    let list = list(&[("Part", about_x(30.0))], &[]);
    let part = Part::whole(brep("clean"), &list, &names(&["Part"]));
    let (s, sizes) = (Settings::default(), Sizes::load().expect("sizes"));
    let a = machinability::analyze("part", &part.brep, &s).expect("analyze");
    let jaws = machinability_plugin::jaws::draw(&part.brep, 0, JawType::Plain, &s, &sizes, &a)
        .expect("jaws");
    let (axes, origin) = part.one_place().expect("one place").parts();
    let there = jaws.moved(axes, origin);
    assert!(near(&[there.middle()], &[part.out(None, jaws.middle())]));
    // Only the move onto the part is another one.
    let (here, there) = (commands(&jaws, &sizes, &[]), commands(&there, &sizes, &[]));
    assert_eq!(here.len(), there.len());
    for (a, b) in here.iter().zip(&there) {
        assert_eq!(a.0, b.0);
        assert_eq!(a == b, a.0 != "solid.move", "{}", a.0);
    }
}
