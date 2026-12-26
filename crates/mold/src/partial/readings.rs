//! The faces, the place and the measures of a step, and the row of a whole pattern as `partial` sees
//! it (CamCraftLabs#1184, CamCraftLabs#1352).
//! Provenance: our own geometry.

use super::{Look, Row, Spot};
use crate::readings::{change_of, same_part, walls_of};
use crate::ring::Repeat;
use machinability::geom::{V, add, scale};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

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

    /// The row of a whole pattern, with a place at each of its turns.
    fn whole(&self, repeat: Repeat) -> Row {
        let n = repeat.turns;
        let spots = |&s: &usize| {
            let p = self.middle(s);
            (0..n).map(move |k| Spot {
                p: self.part.1.turned(p, TAU * k as f64 / n as f64),
                turn: k,
                step: s,
                k,
            })
        };
        Row {
            most: self.change(repeat.shown),
            walls: self.walls(repeat.shown),
            claimed: (0..n).collect(),
            turn_of: BTreeMap::new(),
            at: repeat.steps.iter().flat_map(spots).collect(),
            repeat,
        }
    }

    /// The steps of `rest` and the rows of `partial` that are the step of a whole pattern of `rows`,
    /// further along the same places, join its row (CamCraftLabs#1352): with one arm at exactly the
    /// tolerance, rounding decides on some of its faces that the step is not on every arm. The whole
    /// patterns do not join each other: the two sides of a wall can each have one.
    pub(super) fn join_whole(
        &self,
        rest: &mut Vec<usize>,
        partial: &mut Vec<Row>,
        rows: &mut Vec<Repeat>,
    ) {
        for repeat in std::mem::take(rows) {
            let walls = self.walls(repeat.shown);
            let like = |s: usize| same_part(self.walls(s), walls);
            let mut shown = rest.iter().copied();
            let any = shown.any(like) || partial.iter().any(|r| like(r.repeat.shown));
            if repeat.count < repeat.turns || !any {
                rows.push(repeat);
                continue;
            }
            let mut row = self.whole(repeat);
            self.gather(&mut row, rest, partial, &mut Vec::new());
            rows.push(row.repeat);
        }
    }
}
