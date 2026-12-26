//! Arms with ramps on their top, evenly spaced about Z and each centred on its radius, and the
//! MOLD-WALL-UNIFORM rows of such a part (CamCraftLabs#1352).
//! Provenance: our own test parts.

use super::ribbed_plate::{add_moved, prism, turned};
use machinability::brep::Brep;
use mold::Settings;
use std::collections::BTreeSet;

/// A ramp on an arm: where it starts along the arm, how long it is and how high (mm).
pub type Ramp = (f64, f64, f64);

/// The text of a row and the arms that its faces belong to.
pub type Row = (String, BTreeSet<usize>);

pub struct Arms {
    pub wall: f64,
    pub width: f64,
    pub long: f64,
    /// The distance of the inner end of an arm from Z.
    pub start: f64,
}

impl Arms {
    /// The rows of a part with an arm for each list of ramps.
    pub fn rows(&self, arms: &[Vec<Ramp>]) -> Vec<Row> {
        let empty = || Brep {
            volume: 0.0,
            faces: Vec::new(),
            edges: Vec::new(),
        };
        let mut part = empty();
        for (k, ramps) in arms.iter().enumerate() {
            let mut top = vec![[0.0, self.wall]];
            let mut t = self.wall;
            for (from, long, height) in ramps {
                top.push([*from, t]);
                t += height;
                top.push([from + long, t]);
            }
            let mut outline = vec![[0.0, 0.0], [self.long, 0.0], [self.long, t]];
            outline.extend(top.into_iter().rev());
            let corners: Vec<_> = outline.iter().map(|p| (*p, 0.0)).collect();
            let mut arm = empty();
            let at = [self.start, self.width / 2.0, 0.0];
            add_moved(&mut arm, &prism(&corners, self.width), at);
            let turn = 360.0 / arms.len() as f64 * k as f64;
            add_moved(&mut part, &turned(&arm, turn, 0.0), [0.0; 3]);
        }
        let faces = part.faces.len() / arms.len();
        let c = mold::check("arms", &part, &Settings::default()).expect("the part checks");
        let all = c.report.findings.iter().zip(&c.marks);
        all.filter(|(f, _)| f.rule_id == "MOLD-WALL-UNIFORM")
            .map(|(f, m)| (f.what.clone(), m.faces.iter().map(|f| f / faces).collect()))
            .collect()
    }

    /// The rows of arms with one ramp each, at 2 mm along the arm, of these heights.
    pub fn one_ramp(&self, long: f64, heights: &[f64]) -> Vec<Row> {
        let arms: Vec<_> = heights.iter().map(|&h| vec![(2.0, long, h)]).collect();
        self.rows(&arms)
    }
}
