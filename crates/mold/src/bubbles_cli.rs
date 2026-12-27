//! `mold bubbles --depth MM [options]` (CamCraftLabs#961): the small bubbles that stay in a
//! silicone or a casting resin. Provenance: our own CLI.

use crate::bubbles::{Estimate, Liquid, estimate, in_open_air};
use crate::catalog::{f2, t, tr};
use crate::data::{self, Row, Value};
use crate::render_cli::{needs_value, unknown_argument};
use crate::rules::{self, Rules};
use serde::Serialize;

const KIND: &str = "silicone";
const VISCOSITY: &str = "--viscosity";
const POT_LIFE: &str = "--pot-life";
const DENSITY: &str = "--density";
const MIN_PER_H: f64 = 60.0;
/// Under this a size gets a third decimal, mm.
const FINE_MM: f64 = 0.1;

/// What `--format json` prints.
#[derive(Debug, Serialize)]
struct Output {
    liquid: String,
    source: String,
    depth_mm: f64,
    pressure_bar: Option<f64>,
    #[serde(flatten)]
    values: Liquid,
    /// The sizes at `pressure_bar`.
    #[serde(flatten)]
    estimate: Estimate,
}

/// Runs `mold bubbles` and gives what it prints.
pub fn run(args: &[String]) -> Result<String, String> {
    let (mut id, mut format, mut depth, mut bar) = (None, None, None, None);
    let (mut viscosity, mut minutes, mut density) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        match a.as_str() {
            "--silicone" => id = Some(val(a)?),
            "--depth" => depth = Some(positive(a, &val(a)?)?),
            VISCOSITY => viscosity = Some(positive(a, &val(a)?)?),
            POT_LIFE => minutes = Some(positive(a, &val(a)?)?),
            DENSITY => density = Some(positive(a, &val(a)?)?),
            "--pressure" => {
                let typed = val(a)?.trim().parse().ok();
                let typed = typed.filter(|x: &f64| x.is_finite() && *x >= 0.0);
                bar = Some(typed.ok_or(t("cli.air.pressure"))?);
            }
            "--format" => format = Some(val(a)?),
            other => return Err(unknown_argument(other, "cli.bubbles.usage")),
        }
    }
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(tr!("cli.format.unknown", format = format));
    }
    let depth_mm = depth.ok_or(t("cli.bubbles.usage"))?;

    let rules = rules::rules()?;
    let row = id.map(|id| silicone(&id)).transpose()?;
    let liquid = row.as_ref().map(|r| r.name.clone());
    let liquid = liquid.unwrap_or_else(|| t("cli.bubbles.yours").into());
    let mut sources: Vec<String> = Vec::new();
    let mut missing: Vec<&str> = Vec::new();
    let mut take = |typed: Option<f64>, option, key: &str, read: fn(&Value) -> Option<f64>| {
        let table = || {
            let value = row.as_ref()?.values.get(key).filter(|v| v.checked)?;
            Some((read(value)?, cite(&rules, value)))
        };
        let own = typed.map(|x| (x, t("cli.stretch.typed").to_string()));
        let Some((x, source)) = own.or_else(table) else {
            missing.push(option);
            return 0.0;
        };
        if !sources.contains(&source) {
            sources.push(source);
        }
        x
    };
    // Of a range, the end that keeps more bubbles.
    let values = Liquid {
        viscosity_cp: take(viscosity, VISCOSITY, "mixed_viscosity", |v| {
            let cp = v.unit.as_deref() == Some("cP");
            v.max.or(v.min).filter(|_| cp)
        }),
        pot_life_min: take(minutes, POT_LIFE, "pot_life", |v| {
            let least = v.min.or(v.max)?;
            match v.unit.as_deref() {
                Some("min") => Some(least),
                Some("h") => Some(least * MIN_PER_H),
                _ => None,
            }
        }),
        density_g_cm3: take(density, DENSITY, "specific_gravity", |v| v.min.or(v.max)),
    };
    if !missing.is_empty() {
        let options = missing.join(", ");
        return Err(tr!(
            "cli.bubbles.missing",
            liquid = liquid,
            options = options
        ));
    }
    let estimate =
        estimate(&values, depth_mm).ok_or_else(|| tr!("cli.bubbles.too_thin", liquid = liquid))?;
    let out = Output {
        liquid,
        source: sources.join("; "),
        depth_mm,
        pressure_bar: bar,
        values,
        estimate,
    };
    if format == "json" {
        return serde_json::to_string_pretty(&out)
            .map(|text| text + "\n")
            .map_err(|e| e.to_string());
    }
    Ok(text(&out))
}

fn positive(option: &str, typed: &str) -> Result<f64, String> {
    let x = typed.trim().parse().ok();
    x.filter(|x: &f64| x.is_finite() && *x > 0.0)
        .ok_or_else(|| tr!("cli.bubbles.number", option = option))
}

fn silicone(id: &str) -> Result<Row, String> {
    let mut rows = data::materials()?.rows;
    rows.retain(|_, r| r.kind == KIND);
    let id = id.trim().to_ascii_lowercase();
    rows.remove(&id).ok_or_else(|| {
        let known: Vec<&str> = rows.keys().map(String::as_str).collect();
        tr!("cli.bubbles.silicone", id = id, list = known.join(", "))
    })
}

/// The data sheet and the page of a value.
fn cite(rules: &Rules, v: &Value) -> String {
    let sheet = v.src.as_deref().and_then(|id| rules.sources.get(id));
    let parts = [sheet.map(|s| s.cite.as_str()), v.page.as_deref()];
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

fn size(mm: f64) -> String {
    if mm < FINE_MM {
        format!("{mm:.3}")
    } else {
        f2(mm)
    }
}

fn text(o: &Output) -> String {
    let (v, e) = (&o.values, &o.estimate);
    let mut lines = vec![
        tr!(
            "cli.bubbles.liquid",
            liquid = o.liquid,
            viscosity = v.viscosity_cp,
            minutes = v.pot_life_min,
            density = v.density_g_cm3,
            source = o.source,
            depth = o.depth_mm
        ),
        tr!(
            "cli.bubbles.result",
            small = size(e.stays_under_mm),
            large = size(e.leaves_over_mm)
        ),
    ];
    if let Some(bar) = o.pressure_bar.filter(|bar| *bar > 0.0) {
        lines.push(tr!(
            "cli.bubbles.pressed",
            bar = bar,
            small = size(in_open_air(e.stays_under_mm, bar)),
            large = size(in_open_air(e.leaves_over_mm, bar))
        ));
    }
    lines.push(tr!("cli.bubbles.gap", gap = size(e.gap_mm)));
    lines.push(t("cli.bubbles.limits").to_string());
    lines.join("\n") + "\n"
}
