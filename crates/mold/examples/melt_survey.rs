//! The way of the melt (CamCraftLabs#1471) on each part of a folder: from the middle of the lowest
//! face, how long it takes, or why the way is not known. Prints one line for each part.
//!
//!     cargo run --release -p mold --example melt_survey -- data/mold/parts data/mold/examples
//!
//! Provenance: our own tool.

use machinability::brep::Brep;
use mold::make_checks::tris;
use mold::melt::{melt, straight};
use std::time::Instant;

fn main() -> Result<(), String> {
    for folder in std::env::args().skip(1) {
        let list = std::fs::read_dir(&folder).map_err(|e| format!("{folder}: {e}"))?;
        let mut files: Vec<_> = list.filter_map(|e| Some(e.ok()?.path())).collect();
        files.sort();
        for path in files {
            let name = path.to_string_lossy().into_owned();
            if !name.ends_with(".brep.json") {
                continue;
            }
            let text = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
            let brep = Brep::from_json(&text)?;
            let part = tris(&brep);
            let check = mold::check(&name, &brep, &mold::Settings::default());
            let Some(wall) = check.ok().and_then(|c| c.nominal_wall) else {
                println!("{name}: no wall");
                continue;
            };
            // The middle of the lowest triangle.
            let mid = |t: &[[f64; 3]; 3]| [0, 1, 2].map(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.0);
            let low = part.iter().map(mid).min_by(|a, b| a[2].total_cmp(&b[2]));
            let gate = low.ok_or("no triangle")?;
            let start = Instant::now();
            let found = melt(&part, gate, wall, [0.0, 0.0, 1.0]);
            let ms = start.elapsed().as_millis();
            let line = straight(&part, gate);
            match found {
                Ok(m) => println!(
                    "{name}: {ms} ms, {} triangles, cell {:.2} mm, wall {wall:.2}, way {:.1} mm {:.1}:1, straight {line:.1} mm {:.1}:1, {} place(s), {} weld line(s)",
                    part.len(),
                    m.cell_mm,
                    m.last[0].length_mm,
                    m.last[0].ratio,
                    line / wall,
                    m.last.len(),
                    m.weld_lines.len()
                ),
                Err(e) => println!(
                    "{name}: {ms} ms, {} triangles, wall {wall:.2}, not known: {e:?}",
                    part.len()
                ),
            }
        }
    }
    Ok(())
}
