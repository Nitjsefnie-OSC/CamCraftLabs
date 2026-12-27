//! The Hungarian catalogs of Moldability say what the English says (CamCraftLabs#1107): one word for
//! one thing, no word that names another thing, no suffix and no article at a filled value, and
//! meanings that a reading corrected. tests/marks compares numbers and codes; it cannot see these
//! faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the starts of the Hungarian words that name it.
const TERMS: [(&str, &[&str]); 24] = [
    ("boss", &["dudor"]),
    ("riser", &["tápfej"]),
    ("gusset", &["sarokmerevít"]),
    ("rib", &["bord"]),
    ("undercut", &["alámetsz"]),
    ("lifter", &["ferde kidob"]),
    ("side action", &["oldalmag"]),
    ("shut-off", &["zárófelület"]),
    ("parting line", &["osztóvonal"]),
    ("parting plane", &["osztósík"]),
    ("weld line", &["összecsapási vonal"]),
    ("sink mark", &["beszívód"]),
    ("ingate", &["rávágás"]),
    ("cosmetic face", &["látható lap"]),
    ("projected area", &["vetített"]),
    ("living hinge", &["filmzsanér"]),
    ("texture", &["textúr"]),
    ("crucible", &["tégely"]),
    ("blind hole", &["zsákfurat"]),
    ("flow leader", &["folyássegít"]),
    ("ejector", &["kidob"]),
    ("elongation at break", &["szakadási"]),
    // A hollow of the part is an üreg, the cavity of a mold a formaüreg.
    ("cavity", &["üreg"]),
    ("core", &["mag"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("hu", &TERMS);
}

/// Words that name another thing here.
const NEVER: [(&str, &str); 10] = [
    ("horpad", "a blow makes one; a dent is a bemélyedés"),
    ("síkmar", "a face is a surface: lap"),
    ("biztonsági távolság", "clearance is hézag"),
    ("simító fogás", "a finish is the surface"),
    ("váltólapk", "an insert of a mold is betét"),
    ("megfagy", "metal freezes: megdermed"),
    ("bizonytalan", "it is uncertain: veszélyes"),
    ("folyássegítő bord", "a flow leader is no rib"),
    (
        "zsugorodással csökkentett",
        "a scaled cavity is larger than the part",
    ),
    ("õ", "the letter is ő"),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("hu", &NEVER);
}

/// The word after "a" or "az", and the vowel of a suffix, depend on the sound of the value, which the
/// text does not know: a noun stands between.
#[test]
fn no_article_and_no_suffix_stands_at_a_filled_value() {
    let mut wrong = Vec::new();
    for (id, en, text) in catalog_words::texts("hu") {
        for (at, _) in text.match_indices('{') {
            let before = text[..at].to_lowercase();
            let word = before.rsplit([' ', '(', '\n']).nth(1).unwrap_or_default();
            if before.ends_with(' ') && ["a", "az"].contains(&word) {
                wrong.push(format!("{id}: an article before a value: {text}"));
            }
            let rest = &text[at..];
            let Some((value, after)) = rest.split_once('}') else {
                continue;
            };
            let after = after.strip_prefix('-').unwrap_or(after);
            // `{n}x` is in the English too.
            let end = after
                .find(|c: char| !c.is_lowercase())
                .unwrap_or(after.len());
            if end > 0 && !en.contains(&format!("{value}}}{}", &after[..end])) {
                wrong.push(format!("{id}: a suffix on a value: {text}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Texts whose meaning a reading corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 14] = [
    // A lug as thick as the wall that it stands on, not as its own wall.
    ("cast_junction.lug", "mint a fal, amelyen áll"),
    // No round was found, so the radius is too small.
    ("hinge.radius.none.what", "a sugár kisebb, mint {min} mm"),
    // Round the holes, and no circular holes.
    ("cli.check.usage", "furatok és dudormagok"),
    // The plastic that froze in the runner is taken out, not the channel.
    (
        "make.three_plate.plates",
        "az elosztócsatornában megdermedt műanyagot",
    ),
    // The part sticks, and not the ejection.
    ("mold.rule.MOLD-EJECT.title", "bennszoruló alkatrész"),
    // "A széle" of a hole is its own rim.
    ("mold.rule.MOLD-HOLE-EDGE.title", "az alkatrész széléhez"),
    // A deeper undercut or a harder rubber: an undercut has no hardness.
    ("mold.rule.RUBBER-UNDERCUT.why", "keményebb gumihoz"),
    // Not a safe stretch; "nem biztonságos megnyúlás" is an unsafe one.
    ("cli.stretch.limits", "nem pedig a biztonságos megnyúlást"),
    // Larger by the shrinkage.
    ("mold.rule.MOLD-SHRINK.why", "zsugorodásával nagyobbra"),
    // Undo brings back the state before, not the mold.
    ("fix.undo", "az előző állapotot"),
    // Ready to make, not finished.
    ("score.ready", "kész a gyártásra"),
    // Pour into the basin, never down the sprue.
    ("pour.basin.more", "soha ne közvetlenül az állócsatornába"),
    // Until is "amíg nem".
    ("pour.cool.line", "amíg a fém meg nem szilárdul"),
    // The sprue of a casting; the injection one is a beömlőcsatorna.
    ("page.part_only", "állócsatorn"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("hu", &SAYS);
}

/// `1 hely`, `2 hely`: the noun after a count is singular.
const COUNTS: [(&str, &str); 6] = [
    ("summary.findings.one", "{n} észrevétel:"),
    ("summary.findings.other", "{n} észrevétel:"),
    ("step.places.one", "{n} hely"),
    ("step.places.other", "{n} hely"),
    ("step.stay.one", "{n} hely marad"),
    ("step.stay.other", "{n} hely marad"),
];

#[test]
fn a_noun_after_a_count_is_singular() {
    catalog_words::says("hu", &COUNTS);
}
