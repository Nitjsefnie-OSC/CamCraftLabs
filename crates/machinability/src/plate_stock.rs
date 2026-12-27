//! A little less height, and the part comes out of the next thinner plate (CamCraftLabs#1294): the
//! hint for a flat part that is only just thicker than a plate that dealers have.
//! Provenance: our own geometry; the plate thicknesses are the size lists of two dealers
//! (data/machinability/plate-stock.json, numbers only). How near is near is our own choice.

use crate::brep::Brep;
use crate::geom::V;
use crate::hints::Hint;
use crate::plan::{planes, range};
use crate::rules::Hit;
use crate::settings::Settings;
use crate::text::{sentences, tr};
use crate::{machines::MM_PER_INCH, roundstock};
use serde::Deserialize;

const PLATE_STOCK_JSON: &str = include_str!("../../../data/machinability/plate-stock.json");

/// The hint speaks for at most this much less height, in mm and as a share of the height, and only
/// when the thinner plate is nearer than the thicker one. Our own numbers.
const LESS: f64 = 2.0;
const SHARE: f64 = 0.1;
/// A part comes from plate when it is at least this many times as wide as it is thick. Our own
/// number.
const FLAT: f64 = 2.0;
/// A height within this (mm) of a plate is that plate.
const SAME: f64 = 0.05;
/// Axes within about 1 degree count as the same direction (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;
/// These findings say that the part is bent from sheet: its height is no plate.
const BENT: [&str; 2] = ["MACH-SHEET-PART", "MACH-CLOSED-FOLD"];

#[derive(Debug, Deserialize)]
struct Data {
    lists: Vec<List>,
}

/// The plates of one dealer for these materials, the thinnest first.
#[derive(Debug, Deserialize)]
struct List {
    materials: Vec<String>,
    unit: String,
    sizes: Vec<String>,
}

/// A plate as the trade names it (`25 mm`, `1-1/8 in`), and its thickness in mm.
#[derive(Debug, Clone, PartialEq)]
struct Plate {
    name: String,
    mm: f64,
}

/// `1-1/8` as a number.
fn number(text: &str) -> Option<f64> {
    text.split('-').try_fold(0.0, |sum, part| {
        let part = match part.split_once('/') {
            Some((a, b)) => a.parse::<f64>().ok()? / b.parse::<f64>().ok()?,
            None => part.parse().ok()?,
        };
        Some(sum + part)
    })
}

impl List {
    fn plates(&self) -> Option<Vec<Plate>> {
        let unit = match self.unit.as_str() {
            "mm" => 1.0,
            "in" => MM_PER_INCH,
            _ => return None,
        };
        let plate = |size: &String| {
            let name = format!("{size} {}", self.unit);
            let mm = number(size)? * unit;
            Some(Plate { name, mm })
        };
        self.sizes.iter().map(plate).collect()
    }
}

/// The plate lists for a material, one for each unit; none when no list was read for it.
fn lists(material: &str) -> Result<Vec<Vec<Plate>>, String> {
    let bad = |error: String| tr!("data.plates", error = error);
    let data: Data = serde_json::from_str(PLATE_STOCK_JSON).map_err(|e| bad(e.to_string()))?;
    let own = data.lists.iter();
    own.filter(|l| l.materials.iter().any(|m| m == material))
        .map(|l| l.plates().ok_or_else(|| bad(l.unit.clone())))
        .collect()
}

/// The plate just under `high`, when a little less height is enough for it, and the one that the
/// part needs now.
fn step(plates: &[Plate], high: f64) -> Option<(&Plate, &Plate)> {
    let i = plates.iter().position(|p| p.mm >= high)?;
    let (thin, thick) = (plates.get(i.checked_sub(1)?)?, plates.get(i)?);
    let less = high - thin.mm;
    let near = less <= LESS && less <= SHARE * high && less < thick.mm - high;
    near.then_some((thin, thick))
}

/// The thickness of a flat part: the smallest size of its box, with a flat face on each side.
fn thickness(brep: &Brep) -> Option<f64> {
    let (lo, hi) = brep.bbox();
    let size = [0, 1, 2].map(|k| hi[k] - lo[k]);
    let k = (0..3).min_by(|a, b| size[*a].total_cmp(&size[*b]))?;
    let mut axis: V = [0.0; 3];
    axis[k] = 1.0;
    let ends = |at: f64| {
        planes(brep).any(|f| {
            let (a, b) = range(f, axis);
            f.normal[k].abs() > ALIGN && (a - at).abs() < SAME && (b - at).abs() < SAME
        })
    };
    let wide = (0..3).all(|j| j == k || size[j] >= FLAT * size[k]);
    (wide && ends(lo[k]) && ends(hi[k])).then_some(size[k])
}

/// The hint for the part, or None. It says nothing when the user named the stock, or has the outside
/// faces cut too: the plate must then be thicker by an amount that only the shop knows.
fn text(brep: &Brep, s: &Settings) -> Result<Option<String>, String> {
    if s.stock.is_some() || s.machine_stock_faces || roundstock::find(brep, s.min_grip).is_some() {
        return Ok(None);
    }
    let Some(high) = thickness(brep) else {
        return Ok(None);
    };
    let lists = lists(&s.material)?;
    // As thick as a plate of either unit: the designer chose it.
    let chosen = |p: &Plate| (p.mm - high).abs() <= SAME;
    if lists.iter().flatten().any(chosen) {
        return Ok(None);
    }
    let steps: Vec<String> = lists
        .iter()
        .filter_map(|plates| step(plates, high))
        .map(|(thin, thick)| {
            // Rounded down: a part of this height fits.
            let most = (thin.mm * 100.0 + 1e-6).floor() / 100.0;
            tr!(
                "cheaper.plate_step",
                most = most,
                thin = thin.name,
                thick = thick.name
            )
        })
        .collect();
    if steps.is_empty() {
        return Ok(None);
    }
    let high = (high * 100.0).round() / 100.0;
    let mut all = vec![tr!("cheaper.plate", high = high)];
    all.extend(steps);
    all.push(tr!("cheaper.plate_check"));
    Ok(Some(sentences(&all)))
}

/// Adds the hint to the first setup, after what helps to hold and to find the part: it is about the
/// design and the cost.
pub(crate) fn add(
    hints: &mut [Vec<Hint>],
    brep: &Brep,
    hits: &[Hit],
    s: &Settings,
) -> Result<(), String> {
    let bent = |h: &Hit| BENT.contains(&h.finding.rule_id.as_str());
    if hits.iter().any(bent) {
        return Ok(());
    }
    if let Some(first) = hints.first_mut()
        && let Some(text) = text(brep, s)?
    {
        let id = "thinner_plate".to_string();
        first.push(Hint { id, text });
    }
    Ok(())
}

#[cfg(test)]
#[path = "plate_stock_tests.rs"]
mod tests;
