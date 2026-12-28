//! The language the user chose in the Settings (CamCraftLabs#1504): its tag on a key of its own,
//! so that `describe` and the `design.changed` listener read it on their fixed fuel, and the run
//! that saves the settings keeps the two in step. Provenance: our own code.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::user_storage;
use crate::options;
use serde_json::Value;

/// The language the Settings chose: the tag on its own key and no JSON, so that `describe` and
/// the listener read it on their fixed fuel; "en" when there is none or it is not one the
/// Settings offer.
pub fn chosen() -> String {
    let tag = user_storage::get(options::LANGUAGE_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    if options::known_language(&tag) {
        tag
    } else {
        "en".to_string()
    }
}

/// Keeps the chosen language on its own cheap key beside the settings, wherever the settings are
/// saved (CamCraftLabs#1504).
pub fn remember(values: &Value) -> Result<(), PluginError> {
    let tag = values
        .get("language")
        .and_then(Value::as_str)
        .unwrap_or("en");
    let tag = if options::known_language(tag) {
        tag
    } else {
        "en"
    };
    user_storage::set(options::LANGUAGE_KEY, tag)
}
