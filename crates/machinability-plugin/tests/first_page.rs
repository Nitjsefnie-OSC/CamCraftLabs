//! Before the first check, and on a design without a part, the panel says in one line what to do and
//! beside each grey button why it is grey (CamCraftLabs#1498).
//! Provenance: our own tests.

use machinability_plugin::listen;
use machinability_plugin::make_it::ASK_ENTRY;
use machinability_plugin::report::{Cell, LAYOUT, Widget, first};
use machinability_plugin::text::t;
use serde_json::json;

fn text(cells: &[(String, Cell)], table: &str) -> String {
    let start = format!("/{table}/");
    let rows = cells.iter().filter_map(|(p, c)| match c {
        Cell::Text(t) if p.starts_with(&start) && !p.ends_with("/id") => Some(t.as_str()),
        _ => None,
    });
    rows.collect::<Vec<_>>().join(" ").trim().to_string()
}

/// Each tab: its grey buttons have the reason in the status right under them, and in its table.
#[test]
fn each_tab_says_what_to_do_first() {
    let cells = first(t("panel.first"));
    assert_eq!(
        text(&cells, "summary"),
        "Not checked yet Press Check part first"
    );
    let first_line = "Press Check part first. Until then the other buttons here are grey.";
    for table in ["status", "step", "findings"] {
        assert_eq!(text(&cells, table), first_line, "{table}");
    }
    assert!(!text(&cells, "make").is_empty());
    let Widget::Tabs(tabs) = LAYOUT[3] else {
        panic!("no tabs");
    };
    for (label, child) in tabs {
        let Widget::Group(children) = LAYOUT[*child as usize] else {
            panic!("{label} is no group");
        };
        // The buttons, the status, and one table under it.
        let widgets: Vec<&Widget> = children.iter().map(|c| &LAYOUT[*c as usize]).collect();
        let status = widgets.len() - 2;
        assert_eq!(
            *widgets[status],
            Widget::List { bind: "/status" },
            "{label}"
        );
        let button = |w: &&Widget| matches!(w, Widget::Switched(_));
        assert!(widgets[..status].iter().all(button), "{label}");
    }
    // Only Make it works: its run checks the design first.
    let on: Vec<&str> = cells
        .iter()
        .filter(|(_, c)| *c == Cell::Flag(true))
        .map(|(p, _)| p.as_str())
        .collect();
    assert_eq!(on, [plugin_panel::switch::path(ASK_ENTRY)]);
}

/// After a check of an empty design the reason stands in the panel, and the listener that runs right
/// after it does not take it away; another design does not get it.
#[test]
fn what_a_press_said_stays_on_its_own_design() {
    let why = "There is no part in this design.";
    let empty = json!({"document_id": "a", "revision": "r:1"});
    let kept = listen::said(&empty, why);
    let later = json!({"document_id": "a", "revision": "r:9"});
    assert_eq!(listen::said_on(Some(&kept), &later).as_deref(), Some(why));
    let other = json!({"document_id": "b", "revision": "r:1"});
    assert_eq!(listen::said_on(Some(&kept), &other), None);
    assert_eq!(listen::said_on(None, &empty), None);
    assert_eq!(listen::said_on(Some(&kept), &json!({})), None);
    assert_eq!(text(&first(why), "status"), why);
}
