//! The Czech catalog (locales/cs/; CamCraftLabs#1106): texts whose meaning the reads found changed,
//! the texts of a count, and one word for one thing. The checks that hold for every language are
//! in tests/translations.rs. No native speaker wrote or read this list.
//! Provenance: our own tests, after the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::{Severity, plural};
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, tf, with_language};

/// Every Czech text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let mut ids: Vec<String> = data_ids::all().into_iter().map(|(id, _)| id).collect();
    for (id, _) in CATALOGS.english {
        ids.push(id.to_string());
        if let Some(base) = id.strip_suffix(".other") {
            ids.extend(["few", "many"].map(|form| format!("{base}.{form}")));
        }
    }
    let own = |id: String| CATALOGS.own("cs", &id).map(|text| (id, text));
    ids.into_iter().filter_map(own).collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // "increase only if it sounds good", not "in small steps only"
        (
            "worksheet.values.why",
            "a to jen tehdy, když to zní dobře",
            "jen po malých krocích",
        ),
        // the plug tap, and not the taper tap
        (
            "thread.tough.why",
            "se středním náběhem, ne s dlouhým náběhem",
            "ne se středním",
        ),
        // the corner is larger than the tool, by the factor
        (
            "machinability.rule.MACH-SHARP-CORNER.suggestions.7cf575fc.fix",
            "1.3krát větší, než je poloměr nástroje",
            "menší",
        ),
        // k is a factor of the thickness
        (
            "machinability.rule.MACH-SHEET-BEND.why",
            "k-násobkem tloušťky",
            "násobkem k ",
        ),
        // a smaller bar is refused, a larger one is entered
        (
            "worksheet.stock.bar",
            "menší tyč nepoužívejte",
            "větší tyč nepoužívejte",
        ),
        // the group runs from easy to hard to cut
        (
            "material.check.order",
            "od nejsnáze obrobitelného materiálu po nejhůře obrobitelný",
            "od nejhůře",
        ),
        // the first setup needs jaws or a fixture
        (
            "machinability.rule.MACH-CLAMP.why",
            "jen v měkkých čelistech",
            "jen ve svěráku",
        ),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("cs", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing: a finding is a nález, a design a návrh, the zero of a part its počátek,
/// a corner radius a poloměr.
#[test]
fn one_thing_has_one_name() {
    let wrong = ["zjištění", "připomínk", "projekt", "rádius", "závitořez"];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = text.to_lowercase();
        let hit = wrong.iter().find(|w| lower.contains(**w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A value comes in the nominative, so no preposition or noun that asks for another case stands
/// right before it. A material may follow its own noun ("v materiálu ocel 1018").
#[test]
fn a_filled_value_has_its_case() {
    let prepositions = [
        "v", "ve", "z", "ze", "s", "se", "pro", "od", "do", "k", "ke", "u", "strany", "stranou",
    ];
    let named = [
        "{material}",
        "{side}",
        "{view}",
        "{faces}",
        "{sides}",
        "{places}",
        "{tool}",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        for value in named {
            for (at, _) in text.match_indices(value) {
                let before = text[..at].strip_suffix(' ').unwrap_or_default();
                let word = before.rsplit([' ', '\n', '(']).next().unwrap_or_default();
                if prepositions.contains(&word.to_lowercase().as_str()) {
                    found.push(format!("{id}: {word} {value}: {text}"));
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

/// The first line of a rating: `3 problémy (5 míst)`, and the line of a part without problems.
#[test]
fn the_headline_is_a_sentence() {
    let of = |counts: &[usize]| {
        let all: Vec<Group> = counts.iter().map(|n| group(*n)).collect();
        with_language("cs", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 problém (1 místo)");
    assert_eq!(of(&[1, 1]), "2 problémy (2 místa)");
    assert_eq!(of(&[1, 1, 3]), "3 problémy (5 míst)");
    assert_eq!(of(&[1, 1, 1, 1, 17]), "5 problémů (21 míst)");
    assert_eq!(of(&[1; 22]), "22 problémů (22 míst)");

    let clean = |n: usize| {
        let sides = vec!["horní".to_string(); n];
        with_language("cs", || summary(0, "", &sides, &[]))
    };
    assert!(clean(1).contains("dosažitelné na 1 upnutí (horní)."));
    assert!(clean(2).contains("dosažitelné na 2 upnutí (horní, horní)."));
}

/// A count of bends: `1 ohyb`, `2 ohyby`, `5 ohybů`, and 21 is as 5.
#[test]
fn a_sheet_has_its_bends_in_the_right_form() {
    const FORMS: (&str, &str, &str, &str) = (
        "sheet.what.one",
        "sheet.what.few",
        "sheet.what.many",
        "sheet.what.other",
    );
    let of = |n: usize| {
        let id = plural::pick(&CATALOGS, "cs", n, FORMS);
        with_language("cs", || tf(id, &[("t", &"2.00"), ("n", &n)]))
    };
    for (n, end) in [
        (1, "1 ohyb"),
        (2, "2 ohyby"),
        (4, "4 ohyby"),
        (5, "5 ohybů"),
        (21, "21 ohybů"),
        (22, "22 ohybů"),
    ] {
        assert!(of(n).ends_with(end), "{}", of(n));
    }
}
