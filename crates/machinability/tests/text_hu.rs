//! The Hungarian catalog (locales/hu/; CamCraftLabs#1106): texts whose meaning the reads corrected,
//! one word for one thing, and the words round a filled value. The checks that hold for every
//! language are in tests/translations.rs. No native speaker wrote or read this list.
//! Provenance: our own tests, after the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, tf, with_language};

/// Every Hungarian text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let ids = data_ids::all().into_iter().map(|(id, _)| id);
    let own = |id: String| CATALOGS.own("hu", &id).map(|text| (id, text));
    ids.chain(CATALOGS.english.iter().map(|(id, _)| id.to_string()))
        .filter_map(own)
        .collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // push and pull the part by hand, not "tighten it by hand"
        ("worksheet.hold.jaws", "tolni és húzni", "húzza meg"),
        ("worksheet.hold.jaws_low", "tolni és húzni", "húzza meg"),
        ("worksheet.hold.other", "tolni és húzni", "húzza meg"),
        // tap the block down as long as the parallels still slide
        (
            "worksheet.hold.block",
            "amíg az alátétek még csúsznak",
            "húzza meg kézzel",
        ),
        // fasten the part with a screw in its hole, not "therefore unscrew it"
        (
            "machinability.rule.MACH-HOLD.suggestions.f6f93370.fix",
            "csavar",
            "ennél fogva",
        ),
        // the setups are a plan, not a design
        ("hold.others.none", "felfogási terv", "A terv"),
        // the plug tap, and not the taper tap
        (
            "thread.tough.why",
            "közepes bekezdésű menetfúrót használjon, ne hosszú bekezdésűt",
            "rövid",
        ),
        // the page does not cover these faces; it is not a side of the part
        ("worksheet.step.shaped", "munkalap", "oldal"),
        ("worksheet.too_far", "munkalap", "oldal"),
        // a tap drill hole is a hole, not a drill
        ("tapped.proposed", "menetmagfurat", "magfúró"),
        ("hole.at_tap", "menetmagfurat", "magfúró"),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("hu", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing (scripts/plugin-text/words/hu.json): a pin is no csapszeg, a process after
/// the milling is utólagos, and the page of the shop sheet is a munkalap, for oldal is a side of the
/// part. The letters with a double acute are ő and ű.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "csapszeg",
        "második eljárás",
        "step-fájl",
        "ez az oldal nem",
        "legyártás lap",
        " a illeszt",
        "õ",
        "û",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = text.to_lowercase();
        let hit = wrong.iter().find(|w| lower.contains(**w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The article is "a" or "az" and a suffix has one of two or three vowels, both after the sound of
/// the word beside them, and a filled value is not known: so neither stands at one.
#[test]
fn no_article_and_no_suffix_stands_at_a_filled_value() {
    let mut found = Vec::new();
    for (id, text) in texts() {
        for (at, _) in text.match_indices('{') {
            let before = text[..at].strip_suffix(' ').unwrap_or_default();
            let word = before.rsplit([' ', '\n', '(']).next().unwrap_or_default();
            if ["a", "az"].contains(&word.to_lowercase().as_str()) {
                found.push(format!("{id}: article: {text}"));
            }
            let Some(end) = text[at..].find('}') else {
                continue;
            };
            let after = &text[at + end + 1..];
            let joined: String = after
                .trim_start_matches('-')
                .chars()
                .take_while(|c| c.is_lowercase())
                .collect();
            let unit = ["x", "uin"].contains(&joined.as_str());
            if !(joined.is_empty() || unit) && !after.starts_with("--") {
                found.push(format!("{id}: suffix {joined}: {text}"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A side is an adjective ("felső"), so its noun "oldal" stands after it, unless the text is a
/// list of sides.
#[test]
fn a_side_has_its_noun() {
    let mut found = Vec::new();
    for (id, text) in texts() {
        for (at, value) in text.match_indices("{side}") {
            let after = text[at + value.len()..].trim_start();
            if !after.starts_with("oldal") && !after.is_empty() {
                found.push(format!("{id}: {text}"));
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

/// A noun after a number is singular in Hungarian, so one and other read the same.
#[test]
fn a_noun_after_a_count_is_singular() {
    let of = |counts: &[usize]| {
        let all: Vec<Group> = counts.iter().map(|n| group(*n)).collect();
        with_language("hu", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 probléma (1 hely)");
    assert_eq!(of(&[1, 1, 3]), "3 probléma (5 hely)");

    let clean = |n: usize| {
        let sides = vec!["felső".to_string(); n];
        with_language("hu", || summary(0, "", &sides, &[]))
    };
    assert!(clean(1).contains("minden lap elérhető: 1 felfogás (felső)."));
    assert!(clean(2).contains("minden lap elérhető: 2 felfogás (felső, felső)."));

    for (id, n) in [("sheet.what.one", 1), ("sheet.what.other", 21)] {
        let text = with_language("hu", || tf(id, &[("t", &"2.00"), ("n", &n)]));
        assert!(text.ends_with(&format!("{n} hajlítással")), "{text}");
    }
}
