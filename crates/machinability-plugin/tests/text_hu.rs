//! The Hungarian texts of the panel (locales/hu/; CamCraftLabs#1106): a count, a list, and one word
//! for one thing with the findings. The checks that hold for every language are in
//! tests/translations.rs. Provenance: our own tests, after the reads for CamCraftLabs#1106.

use machinability::text::with_language;
use machinability_plugin::text::{CATALOGS, tlist, tn};

#[test]
fn a_noun_after_a_count_is_singular() {
    let places = ("row.places.one", "row.places.other");
    for n in [0, 1, 2, 21] {
        let text = with_language("hu", || tn(places, n, &[]));
        assert_eq!(text, format!("{n} hely"));
    }
}

#[test]
fn a_list_of_findings_is_plural_from_two() {
    let forms = ("corner.solidcraft.one", "corner.solidcraft.other");
    let of = |n: usize| with_language("hu", || tlist(forms, n, &[("list", &"3, 4")]));
    assert!(of(1).ends_with("(észrevétel: 3, 4)"), "{}", of(1));
    for n in [2, 5, 21] {
        assert!(of(n).ends_with("(észrevételek: 3, 4)"), "{}", of(n));
    }
}

/// The number of a finding is its sorszám, for száma is also how many there are; the Make it page is
/// a munkalap, for lap is a face; and a setup is a felfogás, for beállítás is a setting.
#[test]
fn one_thing_has_one_name_in_the_panel() {
    for (id, _) in CATALOGS.english {
        let text = CATALOGS.own("hu", id).unwrap_or_default().to_lowercase();
        for wrong in ["észrevétel száma", "legyártás lap", "step-fájl", "õ", "û"] {
            assert!(!text.contains(wrong), "{id}: {wrong}: {text}");
        }
    }
    let own = |id| CATALOGS.own("hu", id).unwrap_or_default();
    assert!(own("field.finding_near").contains("sorszáma"));
    assert!(own("status.make_it").contains("munkalap"));
    assert!(own("status.threads.nothing").contains("menetmagfurat"));
}
