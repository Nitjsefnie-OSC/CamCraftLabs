//! The Polish catalog (locales/pl/; CamCraftLabs#1106): texts whose meaning the reads found changed,
//! the texts of a count, and one word for one thing. The checks that hold for every language are
//! in tests/translations.rs. No native speaker wrote or read this list.
//! Provenance: our own tests, after the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::{Severity, plural};
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, tf, with_language};

/// Every Polish text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let mut ids: Vec<String> = data_ids::all().into_iter().map(|(id, _)| id).collect();
    for (id, _) in CATALOGS.english {
        ids.push(id.to_string());
        if let Some(base) = id.strip_suffix(".other") {
            ids.extend(["few", "many"].map(|form| format!("{base}.{form}")));
        }
    }
    let own = |id: String| CATALOGS.own("pl", &id).map(|text| (id, text));
    ids.into_iter().filter_map(own).collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // "increase only if it sounds good", not "in small steps only"
        (
            "worksheet.values.why",
            "i tylko wtedy, gdy dźwięk jest dobry",
            "tylko małymi krokami",
        ),
        // the plug tap, and not the taper tap
        (
            "thread.tough.why",
            "ze średnim nakrojem, nie z długim",
            "nie ze średnim",
        ),
        // the corner is larger than the tool, by the factor
        (
            "machinability.rule.MACH-SHARP-CORNER.suggestions.7cf575fc.fix",
            "około 1.3 promienia narzędzia",
            "mniejsz",
        ),
        // a thinner sheet takes a smaller radius
        (
            "machinability.rule.MACH-SHEET-BEND.suggestions.8a09b78b.fix",
            "im cieńsza blacha, tym mniejszy",
            "większy",
        ),
        // a smaller bar is refused, a larger one is entered
        (
            "worksheet.stock.bar",
            "nie używaj mniejszego",
            "nie używaj większego",
        ),
        // the top is cut until all of it is machined, not wiped clean
        ("worksheet.step.top", "by cała była obrobiona", "oczyści"),
        // the side needs the part turned over; the part does not rotate by itself
        ("round.turned_extra", "część trzeba obrócić", "się obraca"),
        // the group runs from easy to hard to cut
        (
            "material.check.order",
            "od najłatwiejszego do najtrudniejszego",
            "od najtrudniejszego",
        ),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("pl", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing: a finding is an uwaga, a corner a naroże, a wall an ścianka and a face a
/// powierzchnia, a pass a przejście.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "ściana",
        "ściany",
        "narożnik",
        "znalezisk",
        "frezarka cnc",
        "przebieg",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = text.to_lowercase();
        let hit = wrong.iter().find(|w| lower.contains(**w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A value comes in the nominative, so no preposition or noun that asks for another case stands
/// right before it. A material may follow its own noun ("materiał stal 1018").
#[test]
fn a_filled_value_has_its_case() {
    let prepositions = [
        "w", "we", "z", "ze", "na", "dla", "od", "do", "u", "o", "przez", "strony", "stronie",
        "stroną",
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

/// The first line of a rating: `3 problemy (5 miejsc)`, and the line of a part without problems.
#[test]
fn the_headline_is_a_sentence() {
    let of = |counts: &[usize]| {
        let all: Vec<Group> = counts.iter().map(|n| group(*n)).collect();
        with_language("pl", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 problem (1 miejsce)");
    assert_eq!(of(&[1, 1]), "2 problemy (2 miejsca)");
    assert_eq!(of(&[1, 1, 3]), "3 problemy (5 miejsc)");
    assert_eq!(of(&[1, 1, 1, 1, 17]), "5 problemów (21 miejsc)");
    assert_eq!(of(&[1; 22]), "22 problemy (22 miejsca)");

    let clean = |n: usize| {
        let sides = vec!["górna".to_string(); n];
        with_language("pl", || summary(0, "", &sides, &[]))
    };
    assert!(clean(1).contains("dostępne: 1 zamocowanie (górna)."));
    assert!(clean(2).contains("dostępne: 2 zamocowania (górna, górna)."));
}

/// A count of bends: `1 zagięcie`, `2 zagięcia`, `5 zagięć`; 21 is as 5, and 22 as 2.
#[test]
fn a_sheet_has_its_bends_in_the_right_form() {
    const FORMS: (&str, &str, &str, &str) = (
        "sheet.what.one",
        "sheet.what.few",
        "sheet.what.many",
        "sheet.what.other",
    );
    let of = |n: usize| {
        let id = plural::pick(&CATALOGS, "pl", n, FORMS);
        with_language("pl", || tf(id, &[("t", &"2.00"), ("n", &n)]))
    };
    for (n, end) in [
        (1, "1 zagięcie"),
        (2, "2 zagięcia"),
        (4, "4 zagięcia"),
        (5, "5 zagięć"),
        (21, "21 zagięć"),
        (22, "22 zagięcia"),
    ] {
        assert!(of(n).ends_with(end), "{}", of(n));
    }
}
