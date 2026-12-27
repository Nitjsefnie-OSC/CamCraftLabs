//! The Italian texts of the panel (locales/it/; CamCraftLabs#1106): the text that a count shows,
//! lists, and one word for one thing with the findings. The checks that hold for every language are
//! in tests/translations.rs. Provenance: our own tests, after the reads for CamCraftLabs#1106.

use machinability::text::with_language;
use machinability_plugin::text::{CATALOGS, tlist, tn};

#[test]
fn a_count_shows_the_text_of_its_form() {
    let places = ("row.places.one", "row.places.other");
    let of = |n: usize| with_language("it", || tn(places, n, &[]));
    for (n, text) in [
        (0, "0 posizioni"),
        (1, "1 posizione"),
        (2, "2 posizioni"),
        (21, "21 posizioni"),
    ] {
        assert_eq!(of(n), text);
    }
}

#[test]
fn a_list_of_findings_is_plural_from_two() {
    let forms = ("corner.solidcraft.one", "corner.solidcraft.other");
    let of = |n: usize| with_language("it", || tlist(forms, n, &[("list", &"3, 4")]));
    assert!(of(1).ends_with("1 (rilievo 3, 4)"), "{}", of(1));
    for n in [2, 5, 21] {
        let end = format!("{n} (rilievi 3, 4)");
        assert!(of(n).ends_with(&end), "{}", of(n));
    }
}

/// An inside corner gets a raccordo and an outside edge has an arrotondamento, a hole for a tap is a
/// preforo per maschio, and what cracks is said with one verb.
#[test]
fn one_thing_has_one_name_in_the_panel() {
    for (id, _) in CATALOGS.english {
        let text = CATALOGS.own("it", id).unwrap_or_default().to_lowercase();
        for wrong in [
            "riscontr",
            "creparsi",
            "di serie",
            "attrezzaggio",
            "insicur",
        ] {
            assert!(!text.contains(wrong), "{id}: {wrong}: {text}");
        }
    }
    let own = |id| CATALOGS.own("it", id).unwrap_or_default();
    assert!(own("field.intent.square_fit.help").contains("prima del raccordo"));
    assert!(own("status.threads.nothing").contains("preforo per maschio"));
}
