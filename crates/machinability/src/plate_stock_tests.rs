//! Provenance: our own tests of the plate lists and of the step to the next thinner plate.

use super::*;

fn names(material: &str, high: f64) -> Vec<(String, String)> {
    let lists = lists(material).expect("the lists");
    let steps = lists.iter().filter_map(|l| step(l, high));
    steps
        .map(|(a, b)| (a.name.clone(), b.name.clone()))
        .collect()
}

#[test]
fn a_size_reads_as_the_trade_writes_it() {
    for (text, value) in [
        ("25", 25.0),
        ("7/8", 0.875),
        ("1-1/8", 1.125),
        ("2-3/4", 2.75),
    ] {
        assert_eq!(number(text), Some(value), "{text}");
    }
    for text in ["", "a", "1-", "1/b"] {
        assert_eq!(number(text), None, "{text}");
    }
}

#[test]
fn every_list_can_be_read_and_rises() {
    let data: Data = serde_json::from_str(PLATE_STOCK_JSON).expect("the data");
    for list in &data.lists {
        let plates = list.plates().expect("the sizes");
        assert!(plates.windows(2).all(|w| w[0].mm < w[1].mm), "{list:?}");
        for m in &list.materials {
            crate::material::lookup(m).expect("a material of the list");
        }
    }
}

#[test]
fn the_step_goes_to_the_nearer_thinner_plate_only() {
    let own = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(
        names("aluminum-6061", 26.0),
        [own("25 mm", "30 mm"), own("1 in", "1-1/8 in")]
    );
    // 22 mm: 2 mm less is enough for 20 mm plate; 7/8 in plate (22.2 mm) fits as it is.
    assert_eq!(names("aluminum-6061", 22.0), [own("20 mm", "25 mm")]);
    // 3 mm over 15 mm, and 2.1 mm over 5/8 in: too much.
    assert!(names("aluminum-6061", 18.0).is_empty());
    // 1.1 mm over 10 mm, but only 0.9 mm under 12 mm: nearer to the thicker plate.
    assert!(names("aluminum-6061", 11.1).is_empty());
    // 1 mm of 9 mm is more than a tenth.
    assert!(names("aluminum-6061", 9.0).is_empty());
    // Under the thinnest plate, and over the thickest.
    assert!(names("aluminum-6061", 4.0).is_empty());
    assert!(names("aluminum-6061", 101.7).is_empty());
    // Only an inch list was read for this one, and none for that one.
    assert_eq!(names("steel-a36", 26.0), [own("1 in", "1-1/4 in")]);
    assert!(names("brass-c360", 26.0).is_empty());
}
