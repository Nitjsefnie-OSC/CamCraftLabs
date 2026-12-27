//! The Polish texts of the panel (locales/pl/; CamCraftLabs#1106): the text that a count shows,
//! lists, and one word for one thing with the findings. The checks that hold for every language are
//! in tests/translations.rs. Provenance: our own tests, after the reads for CamCraftLabs#1106.

use machinability::text::with_language;
use machinability_plugin::text::{CATALOGS, tlist, tn};

#[test]
fn a_count_shows_the_text_of_its_form() {
    let places = ("row.places.one", "row.places.other");
    let of = |n: usize| with_language("pl", || tn(places, n, &[]));
    for (n, word) in [
        (0, "miejsc"),
        (1, "miejsce"),
        (2, "miejsca"),
        (4, "miejsca"),
        (5, "miejsc"),
        (12, "miejsc"),
        (21, "miejsc"),
        (22, "miejsca"),
        (101, "miejsc"),
    ] {
        assert_eq!(of(n), format!("{n} {word}"));
    }
}

#[test]
fn a_list_of_findings_is_plural_from_two() {
    let forms = ("corner.solidcraft.one", "corner.solidcraft.other");
    let of = |n: usize| with_language("pl", || tlist(forms, n, &[("list", &"3, 4")]));
    assert!(of(1).ends_with("1 (uwaga 3, 4)"), "{}", of(1));
    for n in [2, 5, 21] {
        let end = format!("{n} (uwagi 3, 4)");
        assert!(of(n).ends_with(&end), "{}", of(n));
    }
}

/// The status of a fix that left corners: the verb agrees with the corners that are left.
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
        with_language("pl", || tn(forms, left, &args))
    };
    for (left, verb) in [
        (1, "pozostało"),
        (2, "pozostały"),
        (5, "pozostało"),
        (21, "pozostało"),
        (22, "pozostały"),
    ] {
        let all = 8 + left;
        let want = format!("Zaokrąglono naroża: 8 z {all}, R3.9; X, {verb} bez zmian. S");
        assert_eq!(of(left), want);
    }
}

#[test]
fn one_thing_has_one_name_in_the_panel() {
    for (id, _) in CATALOGS.english {
        let text = CATALOGS.own("pl", id).unwrap_or_default().to_lowercase();
        for wrong in ["ściana", "ściany", "narożnik", "znalezisk"] {
            assert!(!text.contains(wrong), "{id}: {wrong}: {text}");
        }
    }
}
