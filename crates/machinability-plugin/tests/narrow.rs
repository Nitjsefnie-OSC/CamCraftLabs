//! The buttons and the tabs of the panel in every language the Settings offer (CamCraftLabs#1504):
//! `describe` shows them in the chosen language, and the docked panel is about 250 points wide, so
//! no label of a button or a tab may stand outside it. [`WIDTH`] is the panel's width in columns,
//! and a Chinese, Japanese or Korean character takes the room of two ([`plugin_panel::width`]).
//! tests/translations.rs holds the other texts to their places; this one holds the labels the
//! panel draws as widgets. Provenance: our own tests.

use machinability_plugin::report::{LAYOUT, Widget};
use machinability_plugin::text::{CATALOGS, LANGUAGES};
use plugin_panel::rows::WIDTH;
use plugin_panel::width::of;
use std::collections::BTreeSet;
use std::path::Path;

/// The label id of every button and every tab of the layout, in order.
fn labels(out: &mut Vec<&'static str>) {
    for w in &LAYOUT {
        match w {
            Widget::Toolbar(buttons) => out.extend(buttons.iter().map(|(_, label)| *label)),
            Widget::Tabs(tabs) => out.extend(tabs.iter().map(|(label, _)| *label)),
            Widget::Group(_) | Widget::Table { .. } | Widget::Columns { .. } => {}
        }
    }
}

/// The languages of [`LANGUAGES`] with English first, as the Settings offer them.
fn offered() -> Vec<(&'static str, &'static str)> {
    let mut out = vec![("en", "English")];
    out.extend_from_slice(LANGUAGES);
    out
}

#[test]
fn the_buttons_and_tabs_fit_the_panel_in_every_language() {
    let mut ids = Vec::new();
    labels(&mut ids);
    assert!(ids.len() > 20, "only {} labels found", ids.len());
    let mut wrong = Vec::new();
    for (lang, name) in offered() {
        for id in &ids {
            let label = CATALOGS.text(lang, id);
            if of(label) > WIDTH {
                wrong.push(format!(
                    "{lang} ({}): {id}: {} columns: {label}",
                    name,
                    of(label)
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// [`LANGUAGES`] is the languages of `locales/` and of the machinability crate's catalogs, so no
/// language is offered without its texts (CamCraftLabs#1106, #1504).
#[test]
fn the_languages_are_the_catalogs() {
    let dir: BTreeSet<String> =
        std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("locales"))
            .expect("locales")
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_ascii_lowercase())
            .collect();
    let own: Vec<&str> = LANGUAGES.iter().map(|(tag, _)| *tag).collect();
    assert_eq!(own, dir.into_iter().collect::<Vec<_>>());
    let of_findings: Vec<&str> = machinability::text::CATALOGS
        .others
        .iter()
        .map(|(tag, _)| *tag)
        .collect();
    assert_eq!(own, of_findings);
}
