//! The part of the open design, without the fixture bodies that the Machinability plugin draws round
//! it (CamCraftLabs#1085, `machinability::jaws`): the check and Make mold leave them out. Also where
//! the part is placed, for the commands that change it (frame.rs, CamCraftLabs#1382).
//! Provenance: our own code.

use super::apply::take_back;
use super::craft::plugin::files;
use super::craft::plugin::types::PluginError;
use super::{bodies, invalid, run, step_text};
use crate::frame::{Frame, Place, Probe, bounds, in_component, of_body};
use crate::in_place::own_and_copies;
use crate::text::t;
use machinability::jaws;
use serde_json::{Value, json};

/// The bodies of the part, each copy of a component too.
pub(super) fn parts() -> Result<Vec<String>, PluginError> {
    Ok(jaws::parts(&bodies()?))
}

/// The components, their placements and the names of their own bodies.
pub(super) fn components() -> Result<Value, PluginError> {
    run("component.list", &json!({"compact": true, "bodies": true}))
}

/// The bodies that a check reads, and the copies that it leaves out: a copy is the same part again
/// and read as one part with the first it would hide it from the pull (CamCraftLabs#1382).
pub(super) fn to_check() -> Result<(Vec<String>, Vec<String>), PluginError> {
    let all = parts()?;
    // One body is no copy of another one: SolidCraft is not asked.
    if all.len() < 2 {
        return Ok((all, Vec::new()));
    }
    Ok(own_and_copies(&components()?, all))
}

/// The `select.set` parameters for a finding's `row`; the inner error says why it selects nothing.
/// Each entry that goes from a finding to its body goes through here.
pub(super) fn selection(row: &str) -> Result<Result<Value, String>, PluginError> {
    Ok(crate::select_params(row, &parts()?))
}

/// `bodies` as STEP text, by way of the approved folder. The bodies are named, always: SolidCraft
/// then writes each one where it stands in the design, also a part in a moved or turned component.
/// Without names it writes the components of a design as an assembly, with each part in its
/// component's own coordinates, and the check read a moved part at its old place
/// (CamCraftLabs#1382). The fixture bodies and the copies are left out by the same list.
pub(super) fn export(bodies: &[String]) -> Result<String, PluginError> {
    let path = format!("grant:{}", crate::manifest::step_file());
    run(
        "file.export_step",
        &json!({ "bodies": bodies, "path": path }),
    )?;
    Ok(step_text(files::read_file(
        crate::WORK_GRANT,
        crate::STEP_FILE,
    )?))
}

/// How a command on the part takes its points.
pub(super) struct Placed(Option<Frame>);

impl Placed {
    /// The parameters of `command`, planned in the design's coordinates, as SolidCraft takes them.
    pub(super) fn params(&self, command: &str, params: &Value) -> Value {
        match &self.0 {
            Some(frame) => in_component(command, params, frame),
            None => params.clone(),
        }
    }
}

/// Finds out how commands on the part `body` take their points. The inner error is the reason why
/// nothing can be changed. Only a part in a moved component needs the probe, which is deleted again
/// in the same undo step.
pub(super) fn placed(body: &str) -> Result<Result<Placed, &'static str>, PluginError> {
    let frame = match of_body(&components()?, body) {
        Place::Unmoved => return Ok(Ok(Placed(None))),
        Place::Unknown => return Ok(Err(t("fix.place"))),
        Place::Moved(frame) => frame,
    };
    let measured = || -> Result<_, PluginError> {
        let reply = run("inspect.measure", &json!({}))?;
        bounds(&reply, body).ok_or_else(|| invalid("inspect.measure", t("fix.place")))
    };
    let probe = Probe::new(&frame, measured()?);
    let made = run("solid.scale", &probe.params(body))?;
    let after = measured();
    take_back(&[made])?;
    let design = probe.took_the_design(after?);
    Ok(Ok(Placed((!design).then_some(frame))))
}
