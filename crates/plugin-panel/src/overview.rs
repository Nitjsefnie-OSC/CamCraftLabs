//! The full list as a table of four columns (CamCraftLabs#1415), for both plugins: one line for
//! each kind of problem with what it is, where, how bad and how to fix it. The details of the
//! chosen line are a table of one column under it, which each plugin fills.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::Cell;
use crate::rows::broken;
use serde::{Deserialize, Serialize};

/// The most columns (width.rs) of one cell. SolidCraft gives every column the same width and cuts what
/// does not fit; four columns have about 17 characters each in a panel of about 700 points.
pub const CELL: usize = 17;
/// The table of the lines.
pub const BIND: &str = "overview";
/// The keys of the columns, in order.
pub const KEYS: [&str; 4] = ["problem", "where", "bad", "fix"];

/// The row id of the last row of details that are folded: a click on it opens them.
pub const MORE_ROW: &str = "more";
/// The rows of the table that SolidCraft always shows: it gives a table with another one under it
/// what that one leaves, at least four rows with the heading (`ui-egui` `panel_runtime/plugin.rs`
/// `above`, v0.60.2).
const ALWAYS: usize = 3;
/// The rows of folded details, the one that opens them too.
const FOLDED: usize = 6;

/// How many of the `details` rows are drawn under a table of `lines` rows when the rest is folded
/// behind a row [`MORE_ROW`]; none when all are drawn. Long details would leave the table only the
/// few rows that it always has (review of CamCraftLabs#1418), so they stay short until the user
/// opens them.
pub fn folded(details: usize, lines: usize) -> Option<usize> {
    (details > FOLDED && lines > ALWAYS).then_some(FOLDED - 1)
}

/// The rows of the table that has these `cells` ([`rows`]).
pub fn lines_of(cells: &[(String, Cell)]) -> usize {
    cells.len() / (KEYS.len() + 1)
}

/// One line: the row id that a click gives back, and the four texts in the order of [`KEYS`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub id: String,
    pub cells: [String; 4],
}

/// The cells of the table. A text longer than its column goes on in the next row, which has the
/// same row id, so none is cut and a click on either row is the same click.
pub fn rows(lines: &[Line]) -> Vec<(String, Cell)> {
    let mut out = Vec::new();
    let mut k = 0;
    for line in lines {
        let texts = line.cells.each_ref().map(|t| broken(t, CELL, true));
        let high = texts.iter().map(Vec::len).max().unwrap_or_default();
        for row in 0..high {
            out.push((format!("/{BIND}/{k}/id"), Cell::Text(line.id.clone())));
            for (key, text) in KEYS.iter().zip(&texts) {
                let text = text.get(row).cloned().unwrap_or_default();
                out.push((format!("/{BIND}/{k}/{key}"), Cell::Text(text)));
            }
            k += 1;
        }
    }
    out
}
