//! The Italian catalogs of Moldability say what the English says (CamCraftLabs#1107): one word for one
//! thing, no word that names another thing, and meanings that a reading corrected. tests/marks
//! compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the starts of the Italian words that name it.
const TERMS: [(&str, &[&str]); 24] = [
    ("boss", &["risalt"]),
    ("riser", &["materozz"]),
    ("gusset", &["fazzolett"]),
    ("rib", &["nervatur"]),
    ("undercut", &["sottosquadr"]),
    ("lifter", &["estrattor"]),
    ("side action", &["moviment"]),
    ("shut-off", &["chiusura"]),
    ("parting line", &["division"]),
    ("parting plane", &["division"]),
    ("weld line", &["saldatura"]),
    ("sink mark", &["risucch"]),
    ("ingate", &["attacc"]),
    ("cosmetic face", &["a vista"]),
    ("projected area", &["proiettat"]),
    ("living hinge", &["integral"]),
    ("texture", &["goffrat"]),
    ("crucible", &["crogiol"]),
    ("blind hole", &["ciec"]),
    ("flow leader", &["ispessiment"]),
    ("ejector", &["estrattor"]),
    ("elongation at break", &["a rottura"]),
    // A hollow of the part is an incavo.
    ("cavity", &["cavità", "incav"]),
    // The sand core of a casting is an anima.
    ("core", &["masch", "anim"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("it", &TERMS);
}

/// Words that name another thing here.
const NEVER: [(&str, &str); 9] = [
    ("ammaccat", "a blow makes one; a dent is an avvallamento"),
    ("spianatura", "a face is a surface: faccia"),
    ("distanza di sicurezza", "clearance is gioco"),
    ("passata di finitura", "a finish is the surface"),
    ("placchett", "an insert of a mold is inserto"),
    ("congel", "metal freezes: solidificare"),
    ("insicur", "it can mean uncertain: pericoloso"),
    ("nervatura di flusso", "a flow leader is no rib"),
    (
        "ridotto del ritiro",
        "a scaled cavity is larger than the part",
    ),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("it", &NEVER);
}

/// Texts whose meaning a reading corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 12] = [
    // "finché è" can mean "as long as it is"; until is "finché non".
    (
        "mold.rule.MOLD-HOLE-EDGE.suggestions.d2ba7b3a.fix",
        "finché il setto non è",
    ),
    (
        "mold.rule.RUBBER-HOLE.suggestions.624d24fb.fix",
        "finché la profondità non è",
    ),
    ("mold.rule.RESIN-DEGAS.numbers", "finché non è salito"),
    // Pressed by more than the air outside, and not at less than that pressure.
    ("air.pressed", "oltre quella atmosferica"),
    // No round was found, so the radius is too small, and all is not well.
    (
        "hinge.radius.none.what",
        "il raggio è quindi inferiore a {min} mm",
    ),
    // The gates did hardly anything; they did not solve it with an effort.
    ("cast_junction.lug", "non hanno quasi risolto"),
    // Larger by the shrinkage, not larger than it.
    ("mold.rule.MOLD-SHRINK.why", "ingrandita del ritiro"),
    // A thin layer of sand, not a fine one.
    ("pour.vent.more", "strato sottile di sabbia"),
    // A layout for n cavities, not the one with the number n.
    ("make.three_plate.no_fit", "per {n} cavità"),
    // The sand core of a casting, and the core of a mold that makes a hole in a boss.
    ("cast_part.inside", "anima"),
    ("hint.weld.by_boss", "maschio"),
    // A hollow of the part is refused at the parting plane, and no cavity of a mold.
    ("silicone.core.loose", "l'incavo del pezzo"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("it", &SAYS);
}

/// `1 rilievo`, `2 rilievi`: the noun after a count.
const COUNTS: [(&str, &str); 6] = [
    ("summary.findings.one", "{n} rilievo"),
    ("summary.findings.other", "{n} rilievi"),
    ("step.places.one", "{n} posizione"),
    ("step.places.other", "{n} posizioni"),
    ("step.stay.one", "{n} posizione resta"),
    ("step.stay.other", "{n} posizioni restano"),
];

#[test]
fn a_count_has_the_form_of_its_noun() {
    catalog_words::says("it", &COUNTS);
}
