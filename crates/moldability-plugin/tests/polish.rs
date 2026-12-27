//! The Polish catalogs of Moldability say what the English says (CamCraftLabs#1107): one word for one
//! thing, the form of a noun after a count, and meanings that a reading corrected. tests/marks
//! compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the starts of the Polish words that name it.
const TERMS: [(&str, &[&str]); 24] = [
    ("boss", &["występ"]),
    ("riser", &["nadlew"]),
    // A gusset always has its adjective: żebro alone is a rib.
    ("gusset", &["narożn"]),
    ("rib", &["żeb"]),
    ("undercut", &["podcię"]),
    ("lifter", &["skośn"]),
    ("side action", &["suwak"]),
    ("shut-off", &["zamykając"]),
    ("parting line", &["podziału"]),
    ("parting plane", &["podziału"]),
    ("weld line", &["łączenia"]),
    ("sink mark", &["zapadnię"]),
    ("ingate", &["doprowadzając"]),
    ("cosmetic face", &["widoczn"]),
    ("projected area", &["rzut"]),
    ("living hinge", &["filmow"]),
    ("texture", &["tekstur"]),
    ("crucible", &["tygl", "tygiel"]),
    ("blind hole", &["nieprzelotow"]),
    ("flow leader", &["pogrubie"]),
    ("ejector", &["wypych"]),
    ("elongation at break", &["przy zerwaniu"]),
    // A hollow of the part is a wnęka.
    ("cavity", &["gniaz", "gnieźdz", "wnęk"]),
    ("core", &["rdze"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("pl", &TERMS);
}

/// Words that name another thing here.
const NEVER: [(&str, &str); 10] = [
    ("ściana", "a wall is ścianka, a face is powierzchnia"),
    ("ściany", "a wall is ścianka, a face is powierzchnia"),
    ("ścianę", "a wall is ścianka, a face is powierzchnia"),
    ("frezowanie planowe", "a face is a surface: powierzchnia"),
    ("puste przejście", "air is powietrze"),
    ("odstęp bezpieczeństwa", "clearance is luz"),
    ("przejście wykańczające", "a finish is the surface"),
    ("płytka skrawająca", "an insert of a mold is wkładka"),
    ("zamarz", "metal freezes: krzepnąć"),
    (
        "pomniejszony o skurcz",
        "a scaled cavity is larger than the part",
    ),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("pl", &NEVER);
}

/// Texts whose meaning a reading corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 12] = [
    // A hollow of the part is refused at the parting plane, and no cavity of a mold.
    ("silicone.core.loose", "wnęka części"),
    ("cli.make.usage", "wnęka części"),
    // The height of the lowest point is given, and the plane is above it.
    ("check.parting.raised", "który leży na {from} mm"),
    // A high point, not the highest: there is part above it.
    ("silicone.covered", "lokalnie najwyższym"),
    // The fan is cut in steps, not little by little.
    ("make.gate.fan", "schodkowo"),
    // The mold is made around the pattern, not filled around it.
    ("make_cast.reference", "wokół modelu"),
    // The undercut is to be avoided, not the material.
    ("mold.rule.MOLD-STRIP.numbers", "podcięć najlepiej unikać"),
    // A factor names what it multiplies.
    (
        "mold.rule.CAST-RISER.suggestions.f503eae0.fix",
        "1.2 x moduł",
    ),
    // The rubber is harder, and no undercut.
    ("mold.rule.RUBBER-UNDERCUT.why", "twardsza guma"),
    // A coarse thread has a larger pitch, and is no thicker.
    ("thread.pitch.fix", "większym skoku"),
    // Both the glasses and the shield.
    ("pour.safe.wear.line", "okulary ochronne i na nich osłonę"),
    ("step.fixed.must", "trzeba poprawić"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("pl", &SAYS);
}

/// `2 uwagi`, `5 uwag`: the noun after a count, in the case of its sentence.
#[test]
fn a_count_has_the_form_of_its_noun() {
    let forms = [
        ("summary.findings.one", "{n} uwaga"),
        ("summary.findings.few", "{n} uwagi"),
        ("summary.findings.many", "{n} uwag"),
        ("step.places.few", "{n} miejsca"),
        ("step.places.many", "{n} miejsc"),
        ("step.stay.few", "{n} miejsca pozostają"),
        ("step.stay.many", "{n} miejsc pozostaje"),
    ];
    catalog_words::says("pl", &forms);
}
