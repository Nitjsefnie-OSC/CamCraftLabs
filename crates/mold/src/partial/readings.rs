//! The faces, the place and the measures of a step, and the row of a whole pattern as `partial` sees
//! it (CamCraftLabs#1184, CamCraftLabs#1352).
//! Provenance: our own geometry.

use super::{Look, Row, TIE_MM};
use crate::copies::all_but_ties;
use crate::readings::{change_of, walls_of};
use crate::ring::Repeat;
use machinability::geom::{V, add, scale};

impl Look<'_> {
    /// The faces that the two samples of a step stand on.
    pub(super) fn faces(&self, s: usize) -> [usize; 2] {
        [self.steps[s].0, self.steps[s].1].map(|i| self.part.2.samples[i].face)
    }

    /// The place of a step: between its two samples.
    pub(super) fn middle(&self, s: usize) -> V {
        let [a, b] = [self.steps[s].0, self.steps[s].1].map(|i| self.part.2.samples[i].p);
        scale(add(a, b), 0.5)
    }

    /// The change of a step, measured squarely to its flat side.
    pub(super) fn change(&self, s: usize) -> f64 {
        change_of(self.part.2, &self.steps[s])
    }

    /// The thinner and the thicker wall of a step, measured squarely to its flat side.
    pub(super) fn walls(&self, s: usize) -> [f64; 2] {
        walls_of(self.part.2, &self.steps[s])
    }

    /// The steps of `rest` and the rows of `partial` that are the step of a whole pattern of `rows`,
    /// further along the same places, join its row (CamCraftLabs#1352): with one arm at exactly the
    /// tolerance, rounding decides on some of its faces that the step is not on every arm. A step
    /// that is truly under the tolerance at a copy keeps its own row. The whole patterns do not join
    /// each other: the two sides of a wall can each have one.
    pub(super) fn join_whole(
        &self,
        rest: &mut Vec<usize>,
        partial: &mut Vec<Row>,
        rows: &mut Vec<Repeat>,
    ) {
        for repeat in std::mem::take(rows) {
            let whole = repeat.count == repeat.turns && !(rest.is_empty() && partial.is_empty());
            let row = whole.then(|| self.claim(&repeat.steps, repeat.turns));
            let Some(mut row) = row.flatten() else {
                rows.push(repeat);
                continue;
            };
            // Each step of the row marks its places; the row keeps its own numbers and faces.
            self.join(&mut row, repeat.steps.clone());
            row.repeat = repeat;
            let n = row.repeat.turns;
            let tie = |s: usize| all_but_ties(self.part, &self.steps[s], n, TIE_MM);
            let mut ties: Vec<usize> = rest.extract_if(.., |s| tie(*s)).collect();
            // One sample is enough: another one, on the ramp, misses the lowest copy by more. A row
            // that claims every turn, by the samples of each copy, is the whole pattern too.
            let of_ties = |r: &mut Row| {
                r.repeat.count == r.repeat.turns || r.repeat.steps.iter().any(|&s| tie(s))
            };
            let mut rows_of_ties: Vec<Row> = partial.extract_if(.., of_ties).collect();
            self.gather(&mut row, &mut ties, &mut rows_of_ties, &mut Vec::new());
            rest.extend(ties);
            partial.extend(rows_of_ties);
            rows.push(row.repeat);
        }
    }
}
