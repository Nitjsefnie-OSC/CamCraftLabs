//! The part of the open design, without the fixture bodies that the Machinability plugin draws round
//! it (CamCraftLabs#1085, `machinability::jaws`): the check and Make mold leave them out.
//! Provenance: our own code.

use super::craft::plugin::files;
use super::craft::plugin::types::PluginError;
use super::{bodies, run, step_text};
use machinability::jaws;
use serde_json::json;

/// The bodies of the part.
pub(super) fn parts() -> Result<Vec<String>, PluginError> {
    Ok(jaws::parts(&bodies()?))
}

/// The part as STEP text, by way of the approved folder. The bodies are named, always: SolidCraft then
/// writes each one where it stands in the design, a part in a moved or turned component and a copy
/// too. Without names it writes the components of a design as an assembly, with each part in its
/// component's own coordinates, and the check read a moved part at its old place
/// (CamCraftLabs#1382). The fixture bodies are left out by the same list.
pub(super) fn export() -> Result<String, PluginError> {
    let path = format!("grant:{}", crate::manifest::step_file());
    run(
        "file.export_step",
        &json!({ "bodies": parts()?, "path": path }),
    )?;
    Ok(step_text(files::read_file(
        crate::WORK_GRANT,
        crate::STEP_FILE,
    )?))
}
