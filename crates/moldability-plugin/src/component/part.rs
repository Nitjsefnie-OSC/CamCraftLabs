//! The host calls of `check-part` (check_part.rs): read-only, no file, no storage, no panel.
//! Provenance: our own code.

use super::craft::plugin::types::PluginError;
use super::{components, invalid, limits, parts, run, to_failure};
use crate::check_part::{at_most, chosen, wanted};
use crate::direct::Listed;
use crate::failure;
use crate::in_place::{in_moved_component, owning};
use crate::mesh_size::chord;
use crate::text::{t, tf};
use serde_json::{Value, json};

fn checked(params: &Value) -> Result<Value, PluginError> {
    let ask = wanted(params).map_err(|e| invalid("params", e))?;
    let names = chosen(&ask.bodies, parts()?).map_err(PluginError::Unsupported)?;
    // One list for the run: SolidCraft meshes a body only under its component's own name, and a
    // failed call ends the caller's run, so a copy is never asked for (CamCraftLabs#1382).
    let list = components()?;
    let (own, copies): (Vec<&String>, Vec<&String>) =
        names.iter().partition(|name| owning(&list, name).is_some());
    // A copy asked for by name, or a design whose every body is a copy: a normal refusal, which
    // says to ask for the part under its own name.
    if let Some(copy) = copies
        .first()
        .filter(|_| !ask.bodies.is_empty() || own.is_empty())
    {
        return Err(PluginError::Unsupported(tf(
            "error.check_part.copy",
            &[("body", *copy)],
        )));
    }
    at_most(own.len()).map_err(PluginError::Unsupported)?;
    let mut listed = Vec::with_capacity(own.len());
    for name in &own {
        let faces = run("model.faces", &json!({ "body": name }))?;
        let chord = chord(&faces).map_err(PluginError::Unsupported)?;
        let edges = run("model.edges", &json!({ "body": name }))?;
        let mesh = run("model.mesh", &json!({"body": name, "tolerance": chord}))?;
        listed.push((Listed { faces, edges, mesh }, chord));
    }
    if in_moved_component(&listed, || Ok(list.clone()))? {
        return Err(PluginError::Unsupported(t("error.direct.mesh").into()));
    }
    let checked: Vec<String> = own.into_iter().cloned().collect();
    let mut reply =
        crate::check_part::check(&ask.settings, &checked, &listed, Some(limits::memory()))
            .map(|c| c.reply)
            .map_err(PluginError::Unsupported)?;
    // The copies left out of a check that asked for all bodies, and the reply says so.
    reply["bodies_left_out"] = json!(copies);
    Ok(reply)
}

/// The reply of a check, or of one that could not be made: only a cancel stays an error.
pub fn entry(params: &Value) -> Result<Value, PluginError> {
    match checked(params) {
        Err(PluginError::Cancelled) => Err(PluginError::Cancelled),
        Err(e) => {
            // The panel's advice (press Check part) is not the caller's.
            let problem = failure::plain(&to_failure(&e)).problem;
            let todo = t("failure.part.todo");
            Ok(json!({"checked": false, "error": problem, "what_to_do": todo}))
        }
        reply => reply,
    }
}
