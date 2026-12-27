//! The Czech texts of the panel (locales/cs/; CamCraftLabs#1106): the text that a count shows,
//! lists, and one word for one thing with the findings. The checks that hold for every language are
//! in tests/translations.rs. Provenance: our own tests, after the reads for CamCraftLabs#1106.

use machinability::text::with_language;
use machinability_plugin::text::{CATALOGS, tlist, tn};

#[test]
fn a_count_shows_the_text_of_its_form() {
    let places = ("row.places.one", "row.places.other");
    let of = |n: usize| with_language("cs", || tn(places, n, &[]));
    for (n, word) in [
        (0, "míst"),
        (1, "místo"),
        (2, "místa"),
        (4, "místa"),
        (5, "míst"),
        (12, "míst"),
        (21, "míst"),
        (22, "míst"),
        (101, "míst"),
    ] {
        assert_eq!(of(n), format!("{n} {word}"));
    }
}

#[test]
fn a_list_of_findings_is_plural_from_two() {
    let forms = ("corner.solidcraft.one", "corner.solidcraft.other");
    let of = |n: usize| with_language("cs", || tlist(forms, n, &[("list", &"3, 4")]));
    assert!(of(1).ends_with("1 (nález 3, 4)"), "{}", of(1));
    for n in [2, 5, 21] {
        let end = format!("{n} (nálezy 3, 4)");
        assert!(of(n).ends_with(&end), "{}", of(n));
    }
}

/// The status of a fix that left corners: the participle agrees with the corners that are left.
#[test]
fn a_fix_that_left_corners_is_a_sentence() {
    let forms = ("fix.rounded_some.one", "fix.rounded_some.other");
    let of = |left: usize| {
        let all = 8 + left;
        let args: [(&str, &dyn std::fmt::Display); 5] = [
            ("corners", &8),
            ("all", &all),
            ("radius", &"3.9"),
            ("left", &"X"),
            ("score", &"S"),
        ];
        with_language("cs", || tn(forms, left, &args))
    };
    let one = "Zaoblené rohy: 8 z 9, R3.9; X, ponechán, jak byl. S";
    assert_eq!(of(1), one);
    for left in [2, 5, 21] {
        let all = 8 + left;
        let want = format!("Zaoblené rohy: 8 z {all}, R3.9; X, ponechány, jak byly. S");
        assert_eq!(of(left), want);
    }
}

#[test]
fn one_thing_has_one_name_in_the_panel() {
    for (id, _) in CATALOGS.english {
        let text = CATALOGS.own("cs", id).unwrap_or_default().to_lowercase();
        for wrong in ["zjištění", "připomínk", "projekt", "rádius", "závitořez"] {
            assert!(!text.contains(wrong), "{id}: {wrong}: {text}");
        }
    }
}
