//! The Italian catalog (locales/it/; CamCraftLabs#1106): texts whose meaning the reads corrected,
//! the texts of a count, one word for one thing, and the words round a filled value. The checks that
//! hold for every language are in tests/translations.rs. No native speaker wrote or read this list.
//! Provenance: our own tests, after the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, tf, with_language};

/// Every Italian text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let ids = data_ids::all().into_iter().map(|(id, _)| id);
    let own = |id: String| CATALOGS.own("it", &id).map(|text| (id, text));
    ids.chain(CATALOGS.english.iter().map(|(id, _)| id.to_string()))
        .filter_map(own)
        .collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // the limit is at most 100000 mm, not more than it
        (
            "set.size",
            "non oltre 100000 mm",
            "maggiori di 0 e di 100000",
        ),
        // the wall bends away from the tool, not at a place far from it
        (
            "machinability.rule.MACH-THIN-WALL.why",
            "utensile",
            "si flette lontano",
        ),
        // the hole is 5 pitches deeper; the drill is no part of that measure
        (
            "machinability.rule.MACH-THREAD.suggestions.ae33e0a2.fix",
            "5 passi",
            "con la punta almeno",
        ),
        // the part bends or is pulled out, not the piece that stands out
        (
            "worksheet.hold.none.weak",
            "piegherebbero il pezzo",
            "la piegherebbero",
        ),
        // plus and minus are the signs of the angle, not "the more it turns"
        (
            "worksheet.start.angle.why",
            "con il segno più",
            "alto, più gira",
        ),
        // a tap drill hole is a hole, not a drill
        ("tapped.proposed", "preforo per maschio", "punta"),
        ("hole.at_tap", "preforo per maschio", "punta"),
        // the plug tap, and not the taper tap
        (
            "thread.tough.why",
            "imbocco medio, non un maschio con imbocco lungo",
            "imbocco lungo, non",
        ),
        // the top is cut until all of it is machined, not wiped clean
        ("worksheet.step.top", "tutto lavorato", "pulir"),
        // in small steps, and only when it sounds good
        (
            "worksheet.values.why",
            "e solo quando il suono è buono",
            "solo a piccoli passi",
        ),
        // a smaller bar is refused, a larger one is entered
        (
            "worksheet.stock.bar",
            "non usarne una più piccola",
            "non usarne una più grande",
        ),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("it", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing (scripts/plugin-text/words/it.json): a finding is a rilievo, a clamping a
/// piazzamento, a tool that shops sell is standard, and rpm stays rpm.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "riscontr",
        "attrezzaggio",
        "di serie",
        "giri/min",
        "staffa ",
        "cuspide",
        "piastra a seno",
        "piastra a squadra",
        "creparsi",
        "insicur",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = text.to_lowercase();
        let hit = wrong.iter().find(|w| lower.contains(**w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A value has a gender and a number that the text does not know, so no article stands right before
/// it: "del {material}" is wrong for "ghisa". A side is an adjective of "lato", or stands alone
/// before a colon.
#[test]
fn no_article_stands_before_a_filled_value() {
    let articles = [
        "il", "lo", "la", "gli", "le", "un", "uno", "una", "del", "dello", "della", "dei", "degli",
        "delle", "al", "allo", "alla", "ai", "agli", "alle", "dal", "dallo", "dalla", "nel",
        "nello", "nella", "nei", "sul", "sullo", "sulla", "sui",
    ];
    let named = [
        "{material}",
        "{side}",
        "{view}",
        "{faces}",
        "{sides}",
        "{places}",
        "{tool}",
        "{process}",
        "{way}",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        for value in named {
            for (at, _) in text.match_indices(value) {
                let before = text[..at].strip_suffix(' ').unwrap_or(&text[..at]);
                let word = before.rsplit([' ', '\n', '(']).next().unwrap_or_default();
                if articles.contains(&word.to_lowercase().as_str())
                    || before.ends_with('’')
                    || (word.len() > 1 && word.ends_with('\''))
                {
                    found.push(format!("{id}: {word} {value}: {text}"));
                }
                if value == "{side}" && word != "lato" && at > 0 {
                    found.push(format!("{id}: no lato before {value}: {text}"));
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
        with_language("it", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 problema in 1 posizione");
    assert_eq!(of(&[1, 1, 3]), "3 problemi in 5 posizioni");

    let clean = |n: usize| {
        let sides = vec!["superiore".to_string(); n];
        with_language("it", || summary(0, "", &sides, &[]))
    };
    assert!(clean(1).contains("raggiungibili in 1 piazzamento (superiore)."));
    assert!(clean(2).contains("raggiungibili in 2 piazzamenti (superiore, superiore)."));
}

/// A count of bends: `1 piega`, and `2 pieghe` for every other number.
#[test]
fn a_sheet_has_its_bends_in_the_right_form() {
    for (id, n, end) in [
        ("sheet.what.one", 1, "1 piega"),
        ("sheet.what.other", 2, "2 pieghe"),
        ("sheet.what.other", 21, "21 pieghe"),
    ] {
        let text = with_language("it", || tf(id, &[("t", &"2.00"), ("n", &n)]));
        assert!(text.ends_with(end), "{text}");
    }
}
