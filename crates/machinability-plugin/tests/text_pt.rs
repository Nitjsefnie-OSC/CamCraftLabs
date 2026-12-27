//! The Portuguese texts of the panel (locales/pt/; CamCraftLabs#1106): a count, a list, and one word
//! for one thing with the findings. The checks that hold for every language are in
//! tests/translations.rs. Provenance: our own tests, after the reads for CamCraftLabs#1106.

use machinability::text::with_language;
use machinability_plugin::text::{CATALOGS, tlist, tn};

#[test]
fn a_count_shows_the_text_of_its_form() {
    let places = ("row.places.one", "row.places.other");
    for (n, text) in [
        (0, "0 locais"),
        (1, "1 local"),
        (2, "2 locais"),
        (21, "21 locais"),
    ] {
        assert_eq!(with_language("pt", || tn(places, n, &[])), text);
    }
}

#[test]
fn a_list_of_findings_is_plural_from_two() {
    let forms = ("corner.solidcraft.one", "corner.solidcraft.other");
    let of = |n: usize| with_language("pt", || tlist(forms, n, &[("list", &"3, 4")]));
    assert!(of(1).ends_with("1 (achado 3, 4)"), "{}", of(1));
    for n in [2, 21] {
        let end = format!("{n} (achados 3, 4)");
        assert!(of(n).ends_with(&end), "{}", of(n));
    }
}

/// Both Portuguese tags of SolidCraft read this catalog.
#[test]
fn both_portuguese_tags_read_the_catalog() {
    for tag in ["pt", "pt-BR", "pt_BR", "pt-PT"] {
        assert_eq!(CATALOGS.tag(tag), "pt", "{tag}");
    }
}

/// Brazilian words, and one word for one thing.
#[test]
fn one_thing_has_one_name_in_the_panel() {
    for (id, _) in CATALOGS.english {
        let text = CATALOGS.own("pt", id).unwrap_or_default().to_lowercase();
        for wrong in [
            "ficheiro",
            "maquinagem",
            "apara ",
            "constataç",
            "forma de prender",
        ] {
            assert!(!text.contains(wrong), "{id}: {wrong}: {text}");
        }
    }
    let own = |id| CATALOGS.own("pt", id).unwrap_or_default();
    assert!(own("status.threads.nothing").contains("pré-furo de rosca"));
    assert!(own("field.intent.square_fit.help").contains("antes de uma concordância"));
}
