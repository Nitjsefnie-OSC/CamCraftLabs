//! The panel's layout as plain constants, and its declarations as `runtime.ui` in plugin.json
//! holds them (CamCraftLabs#384, #575). The component's `ui-provider.describe` copies the same
//! constants into the WIT records without any JSON ([`crate::wit_ui`]): SolidCraft calls
//! `describe` before every entry of a panel plugin, the `design.changed` listener's too, and the
//! JSON way cost about 700,000 of the listener's fixed 1,000,000 fuel in #389's mock harness.
//! Provenance: our own code against SolidCraft's panel declarations (Apache-2.0), v0.60.2.

use crate::text::Lookup;
use serde_json::{Map, Value, json};

/// One node of the panel's layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Widget {
    /// The children's node numbers.
    Group(&'static [u32]),
    /// (label, child node) per tab.
    Tabs(&'static [(&'static str, u32)]),
    /// (entry, label) per button; each is always on.
    Toolbar(&'static [(&'static str, &'static str)]),
    /// (entry, label) per button that is grey until the panel's data turns it on (switch.rs).
    Switched(&'static [(&'static str, &'static str)]),
    /// A one-column table of text rows with the id `id`; a click calls `on_select`.
    Table {
        bind: &'static str,
        label: &'static str,
        on_select: Option<&'static str>,
    },
    /// A table of several columns of the same width, (key, label) each, with the row id `id`; a
    /// click calls `on_select` (overview.rs breaks the texts to the width).
    Columns {
        bind: &'static str,
        columns: &'static [(&'static str, &'static str)],
        on_select: Option<&'static str>,
    },
}

/// A workspace of the plugin: a tab beside SolidCraft's own, whose ribbon has the actions that are
/// seldom used, with the plugin's panel docked at the right (SolidCraft v0.75.0 `docs/plugins.md`).
/// SolidCraft keeps its ribbon buttons on, so only entries that always do something belong there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Workspace {
    pub id: &'static str,
    /// The plugin's name, on the workspace and on its one ribbon tab: the same in every language.
    pub name: &'static str,
    /// A name of SolidCraft's own icons.
    pub icon: &'static str,
    /// (text id of the name, entries) per group of the ribbon.
    pub groups: &'static [(&'static str, &'static [&'static str])],
}

/// A workspace as plugin.json's JSON, with the panel `panel`.
fn workspace_node(w: &Workspace, panel: &str, text: Lookup) -> Value {
    let groups = w.groups.iter();
    let groups = groups.map(|(name, entries)| json!({"name": text(name), "entries": entries}));
    json!({"id": w.id, "name": w.name, "icon": w.icon, "applies_to": ["part", "assembly"],
        "ribbon": [{"name": w.name, "groups": groups.collect::<Vec<_>>()}],
        "panels": [["right", [panel]]], "builtin_panels": ["browser"]})
}

/// A table that a click does not select.
pub const fn table(bind: &'static str, label: &'static str) -> Widget {
    Widget::Table {
        bind,
        label,
        on_select: None,
    }
}

/// A table as plugin.json's JSON.
fn table_node(
    bind: &str,
    columns: &[(&'static str, &'static str)],
    on_select: Option<&str>,
    text: Lookup,
) -> Value {
    json!({"widget": {"table": {"bind": bind, "row_id": "id",
        "columns": columns
            .iter()
            .map(|(key, label)| json!({"key": key, "label": text(label), "unit": null}))
            .collect::<Vec<_>>(),
        "select": if on_select.is_none() { "none" } else { "single" },
        "on_select": on_select, "on_edit": null}}})
}

/// One layout node as plugin.json's JSON.
fn node(w: &Widget, text: Lookup) -> Value {
    match w {
        Widget::Group(children) => json!({"widget": {"group": children}}),
        Widget::Tabs(tabs) => json!({"widget": {"tabs": tabs
            .iter()
            .map(|(label, child)| json!({"label": text(label), "child": child}))
            .collect::<Vec<_>>()}}),
        Widget::Toolbar(buttons) => json!({"widget": {"toolbar": buttons
            .iter()
            .map(|(entry, label)| json!({"label": text(label), "icon": null, "entry": entry}))
            .collect::<Vec<_>>()}}),
        Widget::Switched(buttons) => json!({"widget": {"toolbar": buttons
            .iter()
            .map(|(entry, label)| json!({"label": text(label), "icon": null, "entry": entry,
                "enabled": {"bind": crate::switch::path(entry)}}))
            .collect::<Vec<_>>()}}),
        Widget::Table {
            bind,
            label,
            on_select,
        } => table_node(bind, &[("text", *label)], *on_select, text),
        Widget::Columns {
            bind,
            columns,
            on_select,
        } => table_node(bind, columns, *on_select, text),
    }
}

/// The declarations of one panel `id` titled `title`, docked right or bottom, first `height`
/// points tall (a manifest hint the WIT records do not carry), with `layout`'s nodes (node 0 is
/// the root), as `runtime.ui` in plugin.json holds them. SolidCraft 0.60.2 gives each column of a
/// table the same width and cuts a cell's text at its edge (CamCraftLabs#309), so all tables but
/// the overview (CamCraftLabs#1415) have one text column. `text` gives the text of the title and of each label ([`crate::text`]).
/// `workspaces` are the plugin's own, each with this panel.
pub fn declarations(
    id: &str,
    title: &'static str,
    height: f64,
    layout: &[Widget],
    workspaces: &[Workspace],
    text: Lookup,
) -> Value {
    let nodes: Vec<Value> = layout.iter().map(|w| node(w, text)).collect();
    let mut panel = Map::new();
    panel.insert("id".into(), json!(id));
    panel.insert("title".into(), json!(text(title)));
    panel.insert("zones".into(), json!(["right", "bottom"]));
    panel.insert("default_height".into(), json!(height));
    panel.insert("layout".into(), json!({"root": 0, "nodes": nodes}));
    let workspaces: Vec<Value> = workspaces
        .iter()
        .map(|w| workspace_node(w, id, text))
        .collect();
    json!({"ui_version": 1, "panels": [Value::Object(panel)], "workspaces": workspaces})
}
