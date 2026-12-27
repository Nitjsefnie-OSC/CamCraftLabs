//! The Czech catalogs of Moldability say what the English says where a reading found that they did
//! not (CamCraftLabs#1107): one word for one thing, the form of a noun after a count, and meanings
//! that were once wrong. tests/marks compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the starts of the Czech words that name it.
const TERMS: [(&str, &[&str]); 25] = [
    ("boss", &["nálit"]),
    // The riser is a nálitek too, so it always has its adjective.
    ("riser", &["napájecí"]),
    ("gusset", &["výztu"]),
    ("rib", &["žeb"]),
    ("undercut", &["podkos"]),
    ("lifter", &["šikm"]),
    ("side action", &["odformován", "šíbr"]),
    ("shut-off", &["dosed"]),
    ("parting line", &["dělicí", "dělicích"]),
    ("parting plane", &["dělicí"]),
    ("weld line", &["studen"]),
    ("sink mark", &["propadlin"]),
    ("runner", &["rozvád"]),
    ("ingate", &["zářez"]),
    ("cosmetic face", &["pohledov"]),
    ("projected area", &["průmět"]),
    ("living hinge", &["filmov"]),
    ("texture", &["dezén"]),
    ("crucible", &["kelím"]),
    ("blind hole", &["slep"]),
    ("flow leader", &["zesílen"]),
    ("ejector", &["vyhaz"]),
    ("elongation at break", &["při přetržení"]),
    ("cavity", &["dutin"]),
    ("core", &["jád", "jader"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("cs", &TERMS);
}

/// Words that name another thing here, or that a reading replaced in every text.
const NEVER: [(&str, &str); 13] = [
    ("dělící", "dělicí: the plane that divides, with a short i"),
    ("guma", "rubber is pryž"),
    ("podříz", "an undercut is podkos"),
    ("rádius", "a radius is poloměr"),
    ("odstupňovan", "a stepped parting line is stupňovitá"),
    ("těsný roh", "a tight corner is příliš ostrý roh"),
    ("zamrz", "metal and plastic freeze: tuhnout"),
    ("bezpečná vzdálenost", "clearance is vůle"),
    ("čelní fréz", "a face is a surface: plocha"),
    ("konstrukční poznámk", "design notes are příručky"),
    ("výlisk", "the part is součást"),
    ("břitov", "an insert of a mold is vložka"),
    ("zmenšen", "a scaled cavity is larger than the part"),
];

#[test]
fn a_replaced_word_does_not_come_back() {
    catalog_words::never_says("cs", &NEVER);
}

/// Texts whose meaning was once wrong or unclear, with the words that carry the meaning.
const SAYS: [(&str, &str); 12] = [
    // The scaled part is larger.
    ("make.script.part", "zvětšen"),
    ("cast_note.shrink", "zvětšen"),
    // The limit is that of the material; the height of the sprue is per length.
    ("gate.reason.flow.over", "pro daný materiál"),
    ("feed_check.sprue.limit", "na jednotku délky"),
    // The mating thread is that of the other part.
    ("thread.pitch.cost", "protikusu"),
    // The flaw inside a thick section has a name.
    ("mold.rule.CAST-RISER.why", "staženina"),
    // The undercut is harder to strip, and has no hardness.
    ("mold.rule.RUBBER-UNDERCUT.why", "obtížnější"),
    // Too thin, too thick: not each thin wall.
    ("step.why.mold-wall", "příliš tenká"),
    ("step.why.mold-wall", "příliš tlustá"),
    // A corner stops the flow; a coating seals the model, and no wax.
    ("mold.rule.MOLD-CORNER.why", "brání toku"),
    (
        "mold.rule.RESIN-INHIBIT.suggestions.9cb7f7ba.fix",
        "uzavíracím nátěrem",
    ),
    // From the thick wall to the thin one.
    ("wall_var.gate", "od tlusté stěny k tenké"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("cs", &SAYS);
}

/// `2 nálezy`, `5 nálezů`: the noun after a count, in the case of its sentence.
#[test]
fn a_count_has_the_form_of_its_noun() {
    let forms = [
        ("summary.findings.one", "{n} nález:"),
        ("summary.findings.few", "{n} nálezy:"),
        ("summary.findings.many", "{n} nálezů:"),
        ("step.places.few", "{n} místa"),
        ("step.places.many", "{n} míst"),
        ("fit.where.few", "{n} dutiny,"),
        ("fit.where.many", "{n} dutin,"),
        ("fix.draft.few", "pro {n} nálezy"),
        // The corners of 2 findings: the genitive.
        ("fix.inside.few", "rohy {n} nálezů"),
        ("step.stay.few", "{n} místa zůstávají"),
        ("step.stay.many", "{n} míst zůstává"),
    ];
    catalog_words::says("cs", &forms);
}
