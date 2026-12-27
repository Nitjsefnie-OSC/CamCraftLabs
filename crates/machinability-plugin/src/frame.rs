//! Where a part in a moved or turned component stands in the design (CamCraftLabs#1382), from the list
//! of the components. SolidCraft takes the points of a plugin's `solid.*` commands in the design's
//! coordinates. `timeline.add` takes a feature as the design file holds it, so in the component's
//! own; the Machinability plugin uses that (placed.rs, CamCraftLabs#1446).
//! Provenance: our own geometry; the placements are those of SolidCraft's documented command
//! `component.list` (its schema: 4 by 4, column by column), and the coordinates of a plugin's
//! commands are read in its source (`crates/engine/src/frames.rs`, Apache-2.0).

use machinability::geom::{V, sub};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// A placement: the three axes of the component and its origin, in the design.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    axes: [V; 3],
    origin: V,
}

impl Frame {
    /// The design's own coordinates.
    pub const DESIGN: Frame = Frame {
        axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        origin: [0.0; 3],
    };

    /// A `transform` of `component.list`; none for one that is no turn and move of a rigid part.
    fn read(m: &Value) -> Option<Frame> {
        let column = |k: usize| {
            let c = m.get(k)?.as_array()?;
            let v = v3(&json!(c.get(..3)?))?;
            let last = c.get(3)?.as_f64()?;
            (last == if k == 3 { 1.0 } else { 0.0 }).then_some(v)
        };
        let frame = Frame {
            axes: [column(0)?, column(1)?, column(2)?],
            origin: column(3)?,
        };
        let square = (0..3).all(|i| {
            (0..3).all(|j| {
                let want = if i == j { 1.0 } else { 0.0 };
                (dot(frame.axes[i], frame.axes[j]) - want).abs() < 1e-6
            })
        });
        square.then_some(frame)
    }

    /// The direction `d` of the component, in the design.
    pub fn turn(&self, d: V) -> V {
        [0, 1, 2].map(|k| (0..3).map(|i| self.axes[i][k] * d[i]).sum())
    }

    /// The point `p` of the component, in the design.
    pub fn out(&self, p: V) -> V {
        let t = self.turn(p);
        [0, 1, 2].map(|k| t[k] + self.origin[k])
    }

    /// The direction `d` of the design in the component.
    pub fn exact_dir_in(&self, d: V) -> V {
        self.axes.map(|a| dot(a, d))
    }

    /// The point `p` of the design in the component.
    pub fn exact_in(&self, p: V) -> V {
        self.exact_dir_in(sub(p, self.origin))
    }

    /// The three axes of the component and its origin, in the design.
    pub fn parts(&self) -> ([V; 3], V) {
        (self.axes, self.origin)
    }

    /// The same placement for a part that lies `by` further in its own coordinates.
    pub fn seen_from(&self, by: V) -> Frame {
        Frame {
            axes: self.axes,
            origin: sub(self.origin, self.turn(by)),
        }
    }

    /// `self` with what is placed in it by `inner`.
    fn then(&self, inner: &Frame) -> Frame {
        Frame {
            axes: inner.axes.map(|a| self.turn(a)),
            origin: self.out(inner.origin),
        }
    }
}

/// A point or direction `[x, y, z]`.
pub(crate) fn v3(v: &Value) -> Option<V> {
    match v.as_array()?.as_slice() {
        [x, y, z] => Some([x.as_f64()?, y.as_f64()?, z.as_f64()?]),
        _ => None,
    }
}

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Where a part is placed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// Its component is not moved, so the two coordinates are the same.
    Unmoved,
    Moved(Frame),
    /// The list does not say, or a move is not captured yet: then the list does not have it.
    Unknown,
}

/// Where the body `name` is placed, from the reply `list` of `component.list` with `compact` and
/// `bodies`.
pub fn of_body(list: &Value, name: &str) -> Place {
    match captured(list, name) {
        None | Some((_, true)) => Place::Unknown,
        Some((Frame::DESIGN, _)) => Place::Unmoved,
        Some((frame, _)) => Place::Moved(frame),
    }
}

/// The captured placement of the body `name`, and whether a move that is not captured comes on top of
/// it: SolidCraft shows the part there, and its commands work on the captured one. None when the list
/// does not say.
pub fn captured(list: &Value, name: &str) -> Option<(Frame, bool)> {
    let mut id = crate::copies::owning(list, name)?;
    let components = list["components"].as_array()?;
    let pending = list["pending_moves"].as_array()?;
    let (mut frame, mut seen, mut on_top) = (Frame::DESIGN, BTreeSet::new(), false);
    // The design itself, 0, has no placement.
    while id != 0 {
        let own = components.iter().find(|c| c["id"] == id)?;
        // A body under its own name is at the first placement of its component.
        let placed = own["occurrences"].get(0)?;
        if !seen.insert(id) {
            return None;
        }
        on_top |= pending.contains(&placed["id"]);
        if !placed["transform"].is_null() {
            frame = Frame::read(&placed["transform"])?.then(&frame);
        }
        id = placed["parent"].as_u64()?;
    }
    Some((frame, on_top))
}

/// The parameters of a `file.export_step` that writes each of `bodies` where it stands in the design.
/// With the bodies alone, SolidCraft 0.74.0 keeps their components, so the file is an assembly with each
/// part in its component's own coordinates. Named faces are written in a flat file, with every body in
/// its place (CamCraftLabs#1338); the names themselves are not read.
pub fn export_in_place(bodies: &[String], path: &str) -> Value {
    json!({"bodies": bodies, "path": path, "persistent_face_names": true})
}

/// The box of the body `name` in the reply of `inspect.measure`: its two corners in the design.
pub fn bounds(measured: &Value, name: &str) -> Option<[V; 2]> {
    let mut bodies = measured["bodies"].as_array()?.iter();
    let b = &bodies.find(|b| b["name"] == name)?["bbox"];
    Some([v3(&b["min"])?, v3(&b["max"])?])
}
