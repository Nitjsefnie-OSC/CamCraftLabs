//! The Portuguese catalog (locales/pt/, in Brazilian Portuguese; CamCraftLabs#1106): texts whose
//! meaning the reads corrected, the texts of a count, one word for one thing, and the words round a
//! filled value. The checks that hold for every language are in tests/translations.rs. No native
//! speaker wrote or read this list.
//! Provenance: our own tests, after the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, tf, with_language};

/// Every Portuguese text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let ids = data_ids::all().into_iter().map(|(id, _)| id);
    let own = |id: String| CATALOGS.own("pt", &id).map(|text| (id, text));
    ids.chain(CATALOGS.english.iter().map(|(id, _)| id.to_string()))
        .filter_map(own)
        .collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // coolant that runs, not "the usual coolant"
        (
            "worksheet.coolant.only",
            "só com fluido de corte em jato contínuo",
            "corrente",
        ),
        // print it when it carries little load, not to see whether it bears little load
        (
            "way.print.what",
            "Se a peça recebe pouca carga",
            "suporta pouca carga",
        ),
        // the end mill must not reach the jaws; the part is between them
        (
            "worksheet.hold.block.why",
            "para que a fresa não chegue",
            "para que ela não chegue",
        ),
        // the sides still have their stock, not the jaws
        (
            "holdways.reason.raw_stock",
            "esses lados ainda têm",
            "eles ainda têm",
        ),
        // the value can be "nenhum (a seco)", and the axis can be a side ("superior")
        (
            "coolant.what",
            "o que a máquina tem: {have}",
            "a máquina tem {have}",
        ),
        ("corner.sharp.what", "direção: {axis}", "ao longo de {axis}"),
        // the slot is straight and open, not the saw
        (
            "machinability.rule.MACH-SMALL-FEATURE.suggestions.28903c41.fix",
            "a ranhura é reta",
            "ela é reta",
        ),
        // turned round on the table, not flipped over
        (
            "machinability.rule.MACH-TRAVEL.suggestions.203c4de3.fix",
            "meia-volta na mesa",
            "vire a peça",
        ),
        // split the part, not its faces
        ("way.pieces.split", "Divida a peça aqui", "Divida em"),
        // the plug tap, and not the taper tap
        (
            "thread.tough.why",
            "entrada média, não um de entrada longa",
            "entrada curta",
        ),
        // a tap drill hole is a hole, not a drill
        ("tapped.proposed", "pré-furo da rosca", "broca"),
        ("hole.at_tap", "pré-furo da rosca", "broca"),
        // a smaller bar is refused, a larger one is entered
        (
            "worksheet.stock.bar",
            "não use uma menor",
            "não use uma maior",
        ),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("pt", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing (scripts/plugin-text/words/pt.json), and the words of Brazil: a chip is a
/// cavaco, a file an arquivo, and a vise a morsa, for torno is a lathe.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "ficheiro",
        "maquinagem",
        "maquinar",
        "apara ",
        "aparas",
        "soldadura",
        "encabadouro",
        "torno para máquinas",
        "constataç",
        "forma de prender",
        "ferramentas de chanfrar",
        "ângulo total",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = text.to_lowercase();
        let hit = wrong.iter().find(|w| lower.contains(**w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The names of the drawn jaws stay English: a rating leaves out the bodies whose names start with
/// `Fixture: `, also those that were drawn in another language.
#[test]
fn the_names_of_the_drawn_jaws_stay_english() {
    for id in ["jaws.prefix", "jaws.fixed", "jaws.movable", "jaws.v"] {
        assert_eq!(CATALOGS.text("pt", id), CATALOGS.text("en", id), "{id}");
    }
}

/// A value has a gender and a number that the text does not know, so neither an article nor a
/// preposition joined with one stands right before it: "do {material}" is wrong for "madeira". A
/// side is an adjective of "lado", or stands at the start.
#[test]
fn no_article_stands_before_a_filled_value() {
    let articles = [
        "o", "a", "os", "as", "um", "uma", "do", "da", "dos", "das", "no", "na", "nos", "nas",
        "ao", "à", "aos", "às", "pelo", "pela", "num", "numa",
    ];
    let named = [
        "{material}",
        "{side}",
        "{view}",
        "{faces}",
        "{sides}",
        "{places}",
        "{process}",
        "{way}",
        "{thread}",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        for value in named {
            for (at, _) in text.match_indices(value) {
                let before = text[..at].strip_suffix(' ').unwrap_or(&text[..at]);
                let word = before.rsplit([' ', '\n', '(']).next().unwrap_or_default();
                if articles.contains(&word.to_lowercase().as_str()) {
                    found.push(format!("{id}: {word} {value}: {text}"));
                }
                if value == "{side}" && word != "lado" && at > 0 {
                    found.push(format!("{id}: no lado before {value}: {text}"));
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

fn group(count: usize) -> Group {
    Group {
        id: 0,
        rule_id: "MACH-FINISH".into(),
        severity: Severity::Note,
        title: String::new(),
        measured: None,
        limit: None,
        why: String::new(),
        count,
        findings: Vec::new(),
    }
}

/// The first line of a rating, and the line of a part without problems.
#[test]
fn the_headline_is_a_sentence() {
    let of = |counts: &[usize]| {
        let all: Vec<Group> = counts.iter().map(|n| group(*n)).collect();
        with_language("pt", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 problema em 1 local");
    assert_eq!(of(&[1, 1, 3]), "3 problemas em 5 locais");

    let clean = |n: usize| {
        let sides = vec!["superior".to_string(); n];
        with_language("pt", || summary(0, "", &sides, &[]))
    };
    assert!(clean(1).contains("em 1 preparação ("), "{}", clean(1));
    assert!(clean(2).contains("em 2 preparações ("), "{}", clean(2));
}

/// A count of bends: `1 dobra`, and `2 dobras` for every other number.
#[test]
fn a_sheet_has_its_bends_in_the_right_form() {
    for (id, n, end) in [
        ("sheet.what.one", 1, "1 dobra"),
        ("sheet.what.other", 2, "2 dobras"),
        ("sheet.what.other", 21, "21 dobras"),
    ] {
        let text = with_language("pt", || tf(id, &[("t", &"2.00"), ("n", &n)]));
        assert!(text.ends_with(end), "{text}");
    }
}
