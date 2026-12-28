//! The entry `make-mold` (CamCraftLabs#576): plans the mold of the open design (make_mold.rs),
//! draws the part check with the mold's findings in the panel, and runs the commands of the
//! plan. SolidCraft makes one plugin call one undo step. A mold that cannot be planned or does
//! not fit is refused with the reason and nothing is changed; a command that fails takes back
//! what the call made.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::apply::{Tab, refuse_in, take_back};
use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, log};
use super::drawn::{draw_kept, mark_made, status};
use super::{
    complete, export, fingerprint, hinge_marks, limits, model_faces, no_place, parts, run, say,
    settings_for, token, values_for, with_pick,
};
use crate::text::{t, tf};
use crate::{make_mold, options};
use serde_json::{Value, json};

fn refuse(why: &str) -> Result<Value, PluginError> {
    refuse_in(Tab::Mold, why)
}

pub(super) fn entry(params: &Value) -> Result<Value, PluginError> {
    let params = &with_pick(params)?;
    let s = settings_for(params)?;
    let marks = hinge_marks(params)?;
    let values = values_for(params)?;
    let machine = options::machine(&values);
    let bodies = parts()?;
    if bodies.len() != 1 {
        return refuse(&make_mold::one_body(&bodies));
    }
    let (token_before, shape_before) = (token()?, fingerprint());
    control::progress(0.1, t("progress.planning"));
    let text = export(&bodies)?;
    let gate = options::gate(&values);
    let mut planned = match make_mold::plan_within(
        &text,
        &s,
        &marks,
        (machine, gate),
        &bodies,
        &model_faces(&bodies),
        Some(limits::memory()),
    ) {
        Ok(p) => p,
        Err(why) => return refuse(&why),
    };
    drop(text);
    // The rows name the faces of the part as it is now: after the mold is made the listener
    // marks them out of date, and an undo gives them back.
    complete(&mut planned.panel, values.clone(), &s, bodies.len());
    draw_kept(&planned.panel, &token_before, shape_before)?;
    let mut reply = planned.reply;
    if let Some(why) = &planned.refusal {
        let mut refused = refuse(why)?;
        refused["check"] = reply;
        return Ok(refused);
    }
    control::progress(0.4, t("progress.making"));
    // The shrinkage scales the part itself; every other command makes the mold in the design.
    if let Some(why) = no_place(&bodies[0])? {
        return refuse(why);
    }
    let mut made = Vec::new();
    for (command, args) in &planned.commands {
        match run(command, args) {
            Ok(r) => made.push(r),
            Err(PluginError::CommandFailed(c)) => {
                take_back(&made)?;
                return refuse(&tf(
                    "make.failed",
                    &[("command", command), ("reason", &c.reason)],
                ));
            }
            Err(e) => return Err(e),
        }
    }
    let text = make_mold::status(&planned.made.plan);
    status(&text)?;
    // The record knows the mold's shape and this line, so the `design.changed` listener of the
    // mold keeps the line instead of marking the panel stale (CamCraftLabs#1503).
    mark_made(fingerprint(), &text)?;
    say(log::Level::Info, &format!("moldability: {text}"));
    reply["made"] = json!(true);
    reply["applied"] = json!(true);
    reply["status"] = json!(text);
    Ok(reply)
}
