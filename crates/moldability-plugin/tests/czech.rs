//! The Czech catalogs of Moldability say what the English says where a reading found that they did
//! not (CamCraftLabs#1107): one word for one thing, the form of a noun after a count, and meanings
//! that were once wrong. tests/marks compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod all_texts;

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// `(id, English, Czech)` of each text, the counted forms with the English of `x.other`.
fn texts() -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for (name, english) in all_texts::all() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../{name}/locales/cs.json"));
        let file = std::fs::read_to_string(path).expect("cs.json");
        let own: BTreeMap<String, Value> = serde_json::from_str(&file).expect("JSON");
        for (id, entry) in own.iter().filter(|(id, _)| !id.starts_with('_')) {
            let base = id.strip_suffix(".few").or_else(|| id.strip_suffix(".many"));
            let en = english
                .get(id)
                .or_else(|| english.get(&format!("{}.other", base?)));
            let en = en.unwrap_or_else(|| panic!("{id} has no English"));
            let text = entry["text"].as_str().expect("text");
            out.push((id.clone(), en.clone(), text.to_string()));
        }
    }
    out
}

/// Fails with every line of `wrong`.
fn assert_none(wrong: Vec<String>) {
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// `text` in lower case without code, placeholders and options (`--gate`), which stay English.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for (n, part) in text.split('`').enumerate() {
        if n % 2 == 0 {
            for c in part.chars() {
                inside = (inside || c == '{') && c != '}';
                out.push(if inside || c == '}' { ' ' } else { c });
            }
        }
    }
    let words = out.split_whitespace().filter(|w| !w.contains("--"));
    words.collect::<Vec<_>>().join(" ").to_lowercase()
}

/// True when the plain English `en` has `term` as a word of its own, in the singular or the plural.
fn names(en: &str, term: &str) -> bool {
    let start = |at: usize| !en[..at].ends_with(|c: char| c.is_alphanumeric() || "_-".contains(c));
    let end = |at: usize| {
        let rest = &en[at + term.len()..];
        let rest = rest.strip_prefix('s').unwrap_or(rest);
        !rest.starts_with(|c: char| c.is_alphanumeric() || "_-".contains(c))
    };
    en.match_indices(term).any(|(at, _)| start(at) && end(at))
}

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
    let mut wrong = Vec::new();
    for (id, en, text) in texts() {
        // A usage text names options and their values.
        if id.ends_with(".usage") {
            continue;
        }
        let (en, own) = (plain(&en), text.to_lowercase());
        for (term, words) in TERMS {
            if names(&en, term) && !words.iter().any(|w| own.contains(w)) {
                wrong.push(format!("{id}: {term} is {words:?}\n  {en}\n  {text}"));
            }
        }
    }
    assert_none(wrong);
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
    let mut wrong = Vec::new();
    for (id, _, text) in texts() {
        for (never, why) in NEVER {
            if text.to_lowercase().contains(never) {
                wrong.push(format!("{id}: {why}\n  {text}"));
            }
        }
    }
    assert_none(wrong);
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
    let all = texts();
    let mut wrong = Vec::new();
    for (id, words) in SAYS {
        match all.iter().find(|(own, _, _)| own == id) {
            Some((_, _, text)) if text.to_lowercase().contains(words) => {}
            Some((_, en, text)) => wrong.push(format!("{id}: no „{words}“\n  {en}\n  {text}")),
            None => wrong.push(format!("{id}: no such text")),
        }
    }
    assert_none(wrong);
}

/// `2 nálezy`, `5 nálezů`: the noun after a count, in the case of its sentence.
#[test]
fn a_count_has_the_form_of_its_noun() {
    let all = texts();
    let mut wrong = Vec::new();
    for (id, words) in [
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
    ] {
        match all.iter().find(|(own, _, _)| own == id) {
            Some((_, _, text)) if text.contains(words) => {}
            other => wrong.push(format!("{id}: no „{words}“: {other:?}")),
        }
    }
    assert_none(wrong);
}
