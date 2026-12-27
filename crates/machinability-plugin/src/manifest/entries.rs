//! The entries of the manifest with their names, and the buttons of the panel (manifest.rs, report.rs
//! `LAYOUT`). Split from manifest.rs to keep each file short.
//! Provenance: our own names against SolidCraft's manifest (`docs/plugins.md`, v0.60.2).

use plugin_panel::Workspace;

/// Each entry with the text ids of its human name and of what it does, in manifest order. The name is the schema `title`:
/// the Plugins-menu row and the dialog title (SolidCraft 0.60.2 refuses an entry `label` on a
/// command entry); the text is the schema `description`, which agents read in `plugin.tools`.
/// "Panel only" entries are the ones only the docked panel calls: SolidCraft leaves them out of
/// the Plugins menu and the Model tab's Plugins group. The entries that CamCraftLabs#307 lists have
/// its names, except `fix`: it rounds every sharp corner unless its dialog says otherwise
/// (CamCraftLabs#309), so "Fix this corner" would be wrong for it.
pub const ENTRIES: [(&str, &str, &str); 32] = [
    ("rate", "entry.rate.title", "entry.rate.text"),
    ("show", "entry.show.title", "entry.show.text"),
    ("settings", "entry.settings.title", "entry.settings.text"),
    ("changed", "entry.changed.title", "entry.changed.text"),
    ("fix", "entry.fix.title", "entry.fix.text"),
    ("fix-row", "entry.fix-row.title", "entry.fix-row.text"),
    ("fix-like", "entry.fix-like.title", "entry.fix-like.text"),
    ("fix-all", "entry.fix-all.title", "entry.fix-all.text"),
    // The panel's corner relief buttons (CamCraftLabs#1285).
    (
        "fix-relieve-diagonal",
        "entry.fix-relieve-diagonal.title",
        "entry.fix-relieve-diagonal.text",
    ),
    (
        "fix-relieve-side",
        "entry.fix-relieve-side.title",
        "entry.fix-relieve-side.text",
    ),
    ("show-all", "entry.show-all.title", "entry.show-all.text"),
    ("log-save", "entry.log-save.title", "entry.log-save.text"),
    // Export report, in the ribbon (CamCraftLabs#574).
    (
        "report-save",
        "button.report-save",
        "entry.report-save.text",
    ),
    // The tab Fix (CamCraftLabs#1386); its button Fix this calls `fix`.
    ("step-back", "entry.step-back.title", "entry.step-back.text"),
    ("step-next", "entry.step-next.title", "entry.step-next.text"),
    ("step-why", "entry.step-why.title", "entry.step-why.text"),
    (
        "step-other",
        "entry.step-other.title",
        "entry.step-other.text",
    ),
    (
        "fix-finding",
        "entry.fix-finding.title",
        "entry.fix-finding.text",
    ),
    (
        "fix-through",
        "entry.fix-through.title",
        "entry.fix-through.text",
    ),
    (
        "fix-shorten",
        "entry.fix-shorten.title",
        "entry.fix-shorten.text",
    ),
    (
        "fix-smaller-drill",
        "entry.fix-smaller-drill.title",
        "entry.fix-smaller-drill.text",
    ),
    (
        "fix-larger-drill",
        "entry.fix-larger-drill.title",
        "entry.fix-larger-drill.text",
    ),
    (
        "fix-grow-radius",
        "entry.fix-grow-radius.title",
        "entry.fix-grow-radius.text",
    ),
    (
        "fix-chamfer-edge",
        "entry.fix-chamfer-edge.title",
        "entry.fix-chamfer-edge.text",
    ),
    (
        "fix-widen-slot",
        "entry.fix-widen-slot.title",
        "entry.fix-widen-slot.text",
    ),
    (
        "set-intent",
        "entry.set-intent.title",
        "entry.set-intent.text",
    ),
    ("intent", "entry.intent.title", "entry.intent.text"),
    // Edit intent, in the ribbon (CamCraftLabs#396).
    (
        crate::intent::EDIT_ENTRY,
        "button.intent-edit",
        "entry.intent-edit.text",
    ),
    // Confirm threads, in the ribbon (CamCraftLabs#616).
    (
        crate::tapped::ENTRY,
        "entry.tap-confirm.title",
        "entry.tap-confirm.text",
    ),
    // Show jaws, in the ribbon (CamCraftLabs#1085).
    (
        crate::jaws::ENTRY,
        "entry.show-jaws.title",
        "entry.show-jaws.text",
    ),
    // The Make it page, and the panel's button for its dialog (CamCraftLabs#1295).
    (
        crate::make_it::ENTRY,
        "entry.make-it.title",
        "entry.make-it.text",
    ),
    (
        crate::make_it::ASK_ENTRY,
        "entry.make-it-ask.title",
        "entry.make-it-ask.text",
    ),
];
/// The buttons at the top of the panel (here and below, the entry and the text id of the label):
/// always there, above the answer (CamCraftLabs#1386).
pub const TOP_BUTTONS: [(&str, &str); 2] = [
    ("rate", "button.rate"),
    ("settings", "entry.settings.title"),
];
/// **Fix this**, alone in its row of the tab Fix: the fix that the step names.
pub const STEP_FIX: [(&str, &str); 1] = [(crate::steps::FIX, "button.step-fix")];
/// The buttons under it.
pub const STEP_BUTTONS: [(&str, &str); 4] = [
    (crate::steps::BACK, "entry.step-back.title"),
    (crate::steps::NEXT, "entry.step-next.title"),
    (crate::steps::WHY, "entry.step-why.title"),
    (crate::steps::OTHER, "entry.step-other.title"),
];
/// The buttons for the whole part, first in the tab All: every corner, and every rule again. What a
/// shop asks for now and then is in the ribbon ([`WORKSPACES`]).
pub const PART_BUTTONS: [(&str, &str); 2] = [
    ("fix-all", "entry.fix-all.title"),
    ("show-all", "entry.show-all.title"),
];
/// The plugin's workspace: the ribbon has the actions that are seldom used, and the panel stands
/// beside it. Its buttons are always on, so each one does something in every design. **Settings**
/// is in the panel too, because its texts send a beginner there.
pub const WORKSPACES: [Workspace; 1] = [Workspace {
    id: super::ID,
    name: super::NAME,
    icon: "ws_design",
    groups: &[
        (
            "ribbon.group.setup",
            &[
                "settings",
                // The design's machining intent (CamCraftLabs#396).
                crate::intent::EDIT_ENTRY,
                // The rating's tap drill proposals (CamCraftLabs#616).
                crate::tapped::ENTRY,
                // The vise jaws of the ways to hold round the part (CamCraftLabs#1085).
                crate::jaws::ENTRY,
            ],
        ),
        // The shop report (CamCraftLabs#574) and the run log.
        ("ribbon.group.save", &["report-save", "log-save"]),
    ],
}];
/// The panel's buttons of the hole and radius fixes (CamCraftLabs#312), one per
/// `machinability::holefix::Action` but the two corner reliefs, which are beside **Fix chosen**
/// ([`FIX_BUTTONS`]), each acting on the row clicked last and only on rows of
/// its own rule: `fix-<action id>`, named as the action's title.
pub const HOLE_BUTTONS: [(&str, &str); 7] = [
    ("fix-through", "entry.fix-through.title"),
    ("fix-shorten", "entry.fix-shorten.title"),
    ("fix-smaller-drill", "entry.fix-smaller-drill.title"),
    ("fix-larger-drill", "entry.fix-larger-drill.title"),
    ("fix-grow-radius", "entry.fix-grow-radius.title"),
    ("fix-chamfer-edge", "entry.fix-chamfer-edge.title"),
    ("fix-widen-slot", "entry.fix-widen-slot.title"),
];
/// The buttons above the findings: they act on the row clicked last or its group. `fix-row` and
/// `fix-like` have their own words here, not their names in [`ENTRIES`]: the button stands above
/// the list whose chosen row it acts on (CamCraftLabs#309).
pub const FIX_BUTTONS: [(&str, &str); 4] = [
    ("fix-row", "button.fix-row"),
    ("fix-like", "button.fix-like"),
    // A corner relief of the chosen row's corners in place of the round (CamCraftLabs#1285).
    ("fix-relieve-diagonal", "entry.fix-relieve-diagonal.title"),
    ("fix-relieve-side", "entry.fix-relieve-side.title"),
];
/// The button of the Make it tab.
pub const MAKE_BUTTONS: [(&str, &str); 1] = [(crate::make_it::ASK_ENTRY, "entry.make-it.title")];
/// The entries only the buttons of the panel and of the ribbon call, besides `show` (the click on a row).
pub const PANEL_ENTRIES: [&str; 12] = [
    "fix-row",
    "fix-like",
    "fix-all",
    "fix-relieve-diagonal",
    "fix-relieve-side",
    "show-all",
    "log-save",
    "report-save",
    crate::steps::BACK,
    crate::steps::NEXT,
    crate::steps::WHY,
    crate::steps::OTHER,
];
