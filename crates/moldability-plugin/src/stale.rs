//! Is the panel's check still of the design as it is now? (CamCraftLabs#566). The last check is
//! kept with the design's token and its shape's fingerprint (the machinability plugin's
//! `rated` module: a fresh token alone does not mean an edit), and the `design.changed` listener
//! compares them. The panel holds one check, so one record is kept.
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use crate::steps::{self, Steps};
use crate::text::t;
use machinability_plugin::{listen, rated};
use plugin_panel::Cell;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

/// The user storage key of the record.
pub const KEY: &str = "listener";

/// The check the panel shows, and the status line that goes with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Last {
    pub document_id: String,
    pub revision: Option<String>,
    pub fingerprint: Option<String>,
    pub status: String,
    /// The answer on top and the sentences of the tab Fix (CamCraftLabs#1386): the listener takes
    /// them away when the design is not the checked one, and gives them back when it is again.
    pub top: [String; 2],
    pub step: Vec<(bool, String)>,
    /// The shape after a successful Make mold, and the line the panel shows for it
    /// (CamCraftLabs#1503): the listener keeps that line for the mold's shape instead of marking
    /// the panel stale, and an undo back to `fingerprint` gives the check back. A record of a
    /// version before Make mold had a success line has none.
    pub made: Option<String>,
    pub made_status: Option<String>,
}

/// What the listener writes on the panel.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub status: String,
    pub cells: Vec<(String, Cell)>,
}

impl Last {
    /// The record of a check of the design `token` names; `None` when it names none.
    pub fn new(token: &Value, fingerprint: Option<String>, status: &str) -> Option<Last> {
        Some(Last {
            document_id: rated::design_id(token)?,
            revision: listen::revision(token),
            fingerprint,
            status: status.into(),
            top: steps::unchecked(),
            step: steps::old(),
            made: None,
            made_status: None,
        })
    }

    /// The record with the answer and the tab Fix of `steps`.
    pub fn with_steps(mut self, steps: &Steps) -> Last {
        (self.top, self.step) = (steps.top(), steps.lines());
        self
    }

    /// The record after a click under the new token `now`: the same check with another status.
    pub fn moved(self, now: &Value, status: &str) -> Option<Last> {
        let (top, step, made, made_status) = (self.top, self.step, self.made, self.made_status);
        let last = Last::new(now, self.fingerprint, status)?;
        Some(Last {
            top,
            step,
            made,
            made_status,
            ..last
        })
    }

    /// Whether `now` is the shape after the mold of a successful Make mold (CamCraftLabs#1503).
    pub fn is_made(&self, now: Option<&str>) -> bool {
        matches!((self.made.as_deref(), now), (Some(a), Some(b)) if a == b)
    }

    /// The record with the shape and the line of a successful Make mold (CamCraftLabs#1503).
    pub fn with_made(mut self, shape: Option<String>, status: &str) -> Last {
        self.made = shape;
        self.made_status = Some(status.to_string());
        self
    }

    /// The line of a press on the panel when the design `token` names has another shape.
    pub fn why_old(&self, token: &Value) -> &'static str {
        if rated::design_id(token).is_some_and(|id| id != self.document_id) {
            t("status.other_design")
        } else {
            t("status.stale")
        }
    }

    /// The cells that take the answer and the steps of this check off the panel.
    pub fn take_away(&self) -> Vec<(String, Cell)> {
        steps::cells_over(&steps::unchecked(), &steps::old(), &self.step)
    }

    /// The record as user storage keeps it.
    pub fn to_json(&self) -> Value {
        json!({"document_id": self.document_id, "revision": self.revision,
            "fingerprint": self.fingerprint, "status": self.status,
            "top": self.top, "step": self.step,
            "made": self.made, "made_status": self.made_status})
    }

    /// The record from [`Last::to_json`]'s value; `None` for one that names no design.
    pub fn from_json(v: &Value) -> Option<Last> {
        let text = |key: &str| v.get(key).and_then(Value::as_str).map(String::from);
        Some(Last {
            document_id: text("document_id")?,
            revision: text("revision"),
            fingerprint: text("fingerprint"),
            status: text("status").unwrap_or_default(),
            // A record of a version before the steps has none.
            top: read(v, "top").unwrap_or_else(steps::unchecked),
            step: read(v, "step").unwrap_or_else(steps::old),
            made: text("made"),
            made_status: text("made_status"),
        })
    }

    /// Whether the panel's rows name the faces of a design with the shape `now`: what a click
    /// on a finding needs. The design's id does not say it: SolidCraft gives a design a new one
    /// each time it opens it.
    pub fn is_of_shape(&self, now: Option<&str>) -> bool {
        matches!((self.fingerprint.as_deref(), now), (Some(a), Some(b)) if a == b)
    }

    fn is_checked_token(&self, token: &Value) -> bool {
        let now = listen::revision(token);
        now.is_some() && now == self.revision
    }
}

fn read<T: DeserializeOwned>(v: &Value, key: &str) -> Option<T> {
    serde_json::from_value(v.get(key)?.clone()).ok()
}

/// The listener's reply and what it writes on the panel (`None`: leave the panel as it is).
/// The same shape under a new token (a click on a finding, an undo) gives the check's own
/// status, answer and steps back, in case an edit in between marked it out of date; else "Ready to
/// make" and the steps go away with the shape that they are about (CamCraftLabs#1386).
pub fn changed(
    last: Option<&Last>,
    token: &Value,
    fingerprint: impl FnOnce() -> Option<String>,
) -> (Value, Option<Shown>) {
    let Some(last) = last.filter(|_| rated::design_id(token).is_some()) else {
        return (json!({"checked": false}), None);
    };
    // A design of another one, and the click's own token, need no measurement of the shape.
    if rated::design_id(token).as_deref() != Some(last.document_id.as_str()) {
        return (
            json!({"checked": true, "stale": true}),
            Some(Shown {
                status: t("status.other_design").into(),
                cells: last.take_away(),
            }),
        );
    }
    if last.is_checked_token(token) {
        return (json!({"checked": true, "stale": false}), None);
    }
    let now = fingerprint();
    // The mold of a successful Make mold is the panel's work now: its line stays until the
    // design changes again, and an undo back to the checked shape gives the check back
    // (CamCraftLabs#1503).
    if last.is_made(now.as_deref()) {
        return (
            json!({"checked": true, "stale": false}),
            Some(Shown {
                status: last
                    .made_status
                    .clone()
                    .unwrap_or_else(|| last.status.clone()),
                cells: steps::cells(&last.top, &last.step),
            }),
        );
    }
    match (last.fingerprint.as_deref(), now) {
        (Some(a), Some(b)) if a == b => (
            json!({"checked": true, "stale": false}),
            Some(Shown {
                status: last.status.clone(),
                cells: steps::cells(&last.top, &last.step),
            }),
        ),
        _ => (
            json!({"checked": true, "stale": true}),
            Some(Shown {
                status: t("status.stale").into(),
                cells: last.take_away(),
            }),
        ),
    }
}
