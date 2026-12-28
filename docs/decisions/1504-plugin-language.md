---
issue: 1504
summary: "the plugin's language is a setting of each plugin: a Language field in the Settings, kept with the other settings and mirrored on its own cheap key for describe and the listener; plugin.json labels stay English"
---

## CamCraftLabs#1504 - the plugin's language is a setting, not the window's

SolidCraft's plugin API does not tell a plugin the language of its window (its `docs/plugins.md` of v0.75.0 names the window's language once, for SolidCraft's own error messages, and has no field, capability or call for a plugin), so with SolidCraft in German both plugins stayed English (the window test of CamCraftLabs#1499, point 14). Refs CamCraftLabs#1106 and CamCraftLabs#1107, which made the catalogs.

### The language is a Language field in each plugin's Settings, kept with the other settings

**Decided.** Each plugin's settings dialog (the `rate` dialog of Machinability, the `check` dialog of Moldability) has a **Language** field: English and every language of the plugin's catalogs, each by its own name, which no translation changes. The chosen tag is one more dialog value, so it is kept with the other settings and the dialog shows it again. Every entry run, the `design.changed` listener and `ui-provider.describe` wrap their work in `machinability::text::with_language`, the one thread-local of the analysis crates: the plugin's texts, the findings' texts and the refusals follow it at once.

**Why.** The issue asks for what a plugin can do itself: a setting, not a window fact. `with_language` already sets both catalogs (the plugin's own and the findings'), so one wrap covers the panel, the refusals and the findings with no second lookup path. A language is named by its own name (Deutsch, 日本語), as Moldability's web page already does, so no translation of the name itself is needed.

**Dropped.** Waiting for SolidCraft to give the window's language: the API has no call for it, and the issue asks what can be done now; when the API has it, `language()` stays the one place to read it and the setting becomes the default. A language list hard-coded in the web page's sense for Machinability: its locales had no names, so `LANGUAGES` in `src/text.rs` lists them and `tests/narrow.rs` holds the list to `locales/` and to the machinability crate's catalogs, so no language is offered without its texts.

**Cost to change.** Low. When SolidCraft gives the window's language, the component reads it instead of the stored tag; the field and the catalogs stay.

### The chosen tag is mirrored on its own user-storage key, because describe and the listener run on a fixed fuel

**Decided.** Wherever a plugin saves the settings, it also writes the chosen tag under the user-storage key `language`, as one small JSON string (SolidCraft's user storage keeps JSON values only). `describe` and the start of every entry read that key: one storage call and a six-byte parse.

**Why.** SolidCraft calls `describe` before every entry, the listener's too, on the listener's fixed 1,000,000 fuel (CamCraftLabs#384); the JSON way cost about 700,000 of it once (#389). Parsing the whole settings object there would put the listener's cap at risk, and the issue says the cap has to hold. The tag is a few bytes of JSON.

**Dropped.** Reading and parsing the stored settings in `describe`: the fuel risk above. A language in the design's data: the language is the user's, not the design's, and the design data is read by the listener too.

**Cost to change.** Low. If SolidCraft raises the listener's fuel or gives `describe` a cheaper host, the mirror can go and `describe` can read the settings.

### The labels of plugin.json stay English, and the panel's widgets follow the setting

**Decided.** The docs pages of both plugins say what stays English — the ribbon buttons, the Plugins-menu rows, the dialog titles and fields, the install card — because `plugin.json` is made when the package is built, before SolidCraft knows any setting. The panel's own buttons and tabs are not in that case: `ui-provider.describe` looks their labels up at run time, in the chosen language.

**Why.** The issue asks the docs to state what stays English and why. The split is not a choice but where the text lives: `plugin.json` is fixed at build, `describe` runs per call.

**Dropped.** Translating `plugin.json` per language: one package per language, and SolidCraft installs by id. Leaving the panel's widgets English too: the issue's width paragraph asks for the buttons and the tabs in every language whose labels can be shown, which is them.

**Cost to change.** Low. A future SolidCraft that reads dialog titles from the plugin at run time would let the field titles follow the setting too.

### The buttons and the tabs are held to the panel's width in every language

**Decided.** `tests/narrow.rs` of both plugins walks the panel layout and checks every button and tab label of every language the Settings offer against `plugin_panel::rows::WIDTH` (44 columns, a CJK character two), the width the docked panel shows at its opening width (about 250 points, CamCraftLabs#1499). Every label of every language fits today, so no wording changed; the test keeps it so.

**Why.** The issue: when a language can be chosen, the buttons and the tabs have to be checked in every language, and the long ones need shorter words. The check is the shared width, so a layout fix in `plugin-panel` holds both panels at once (CamCraftLabs#575).

**Dropped.** A per-language width table: one number already means the panel. Shortening labels before a test shows one too long: the translations are reviewed work, and none is too long today.

**Cost to change.** Low. If SolidCraft narrows the panel, `WIDTH` or the test's bound changes in one place.
