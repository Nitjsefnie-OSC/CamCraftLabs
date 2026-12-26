//! The width of a text in a panel (review of CamCraftLabs#1418): a Chinese, Japanese or Korean
//! character counts as two, and a word that is cut in a narrow cell shows a hyphen.
//! Provenance: our own tests.

use plugin_panel::overview::{BIND, CELL, Line, folded, rows};
use plugin_panel::width::of;
use plugin_panel::{Cell, WIDTH, rows_of, wrap};

/// The first column of the table for one text.
fn column(text: &str) -> Vec<String> {
    let mut line = Line::default();
    line.cells[0] = text.into();
    let cells = rows(&[line]).into_iter();
    let first =
        cells.filter(|(p, _)| p.starts_with(&format!("/{BIND}/")) && p.ends_with("/problem"));
    first
        .map(|(_, c)| match c {
            Cell::Text(t) => t,
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn a_wide_character_counts_as_two() {
    assert_eq!(of("abc"), 3);
    assert_eq!(of("Ø5,5 äß Щ"), 9);
    for text in ["薄い壁", "얇은벽", "壁太薄", "（１）"] {
        assert_eq!(of(text), 6, "{text}");
    }
    for text in [
        "壁が薄すぎて加工できません。工具が届きません。",
        "벽이 너무 얇아서 가공할 수 없습니다",
    ] {
        let cells = column(text);
        assert!(cells.len() > 1);
        assert!(cells.iter().all(|r| of(r) <= CELL), "{cells:?}");
        assert_eq!(cells.concat().replace(' ', ""), text.replace(' ', ""));
    }
    let long = "壁".repeat(50);
    assert_eq!(wrap(&long, WIDTH)[0].chars().count(), WIDTH / 2);
    let cut = rows_of(&long, 1);
    assert!(of(&cut[0]) <= WIDTH && cut[0].ends_with("..."), "{cut:?}");
    // At least one character goes into a row, however narrow it is.
    assert_eq!(wrap("壁壁", 1), ["壁", "壁"]);
}

#[test]
fn a_long_word_in_a_cell_is_cut_with_a_hyphen() {
    assert_eq!(
        column("Sammanflytningslinje"),
        ["Sammanflytningsl-", "inje"]
    );
    assert_eq!(column("Bearbeitungsaufmaß"), ["Bearbeitungsaufm-", "aß"]);
    // Not in a number, and not where a word has its own mark.
    assert_eq!(column("12345678901234567890"), ["12345678901234567", "890"]);
    assert_eq!(
        column("Entformungsnaht-/Kante"),
        ["Entformungsnaht-/", "Kante"]
    );
    // The other rows of a panel have names in them: nothing is added there.
    assert_eq!(wrap(&"x".repeat(50), WIDTH).concat(), "x".repeat(50));
}

#[test]
fn only_long_details_under_a_long_table_are_folded() {
    assert_eq!(folded(40, 3), None, "SolidCraft always shows three rows");
    assert_eq!(folded(6, 30), None);
    assert_eq!(folded(7, 4), Some(5));
}
