//! What the two soft jaws touch (CamCraftLabs#1294), measured at places along the jaws: at each
//! place, the height that both sides of the part have there. The two sides are seen square to the
//! jaws, so a side that leans or is round counts as high as it stands (the shop mills the block to
//! it), and how a modeller splits a side into faces changes nothing.
//! Provenance: our own geometry on the triangles of the faces.

use crate::brep::Face;
use crate::jaws_geo::TOUCH;
use crate::soft_places::{Axes, Flat, Heights, SAME, pieces, seen};

/// The jaws: how high up they reach at most (along `z`), how wide they are, and the least height
/// and length to touch.
pub(crate) struct Reach {
    pub ceiling: f64,
    pub wide: f64,
    pub min: f64,
}

impl Reach {
    /// How much of a height counts: where the places that have it are shorter together than the
    /// grip (the tips of teeth), only that share of it.
    pub fn counts(&self, height: f64, length: f64) -> f64 {
        height * (length / (self.min - TOUCH)).min(1.0)
    }

    /// Whether what counts is at least the grip.
    pub fn enough(&self, counts: f64) -> bool {
        counts >= self.min - TOUCH
    }
}

/// Where both jaws touch the part best.
#[derive(Debug)]
pub(crate) struct Contact {
    /// At every place that counts in `length`, both jaws touch at least this height.
    pub height: f64,
    /// All these places together, without the gaps between them (a slot, the space between teeth).
    pub length: f64,
    /// The middle of the jaws, along `x`.
    pub middle: f64,
    /// The highest point that both touch there, along `z`.
    pub top: f64,
}

/// So many heights are tried first when there are more.
const SAMPLES: usize = 64;

/// A piece of the length: what both sides have there.
struct Cell {
    ends: [f64; 2],
    height: f64,
    top: f64,
}

/// The places along the jaws where both jaws touch the most: the largest height by length, of the
/// places between the ends of the jaws. They reach over at least the grip of the settings, so the
/// part does not turn, and the height is at least the grip too. Where the places are shorter
/// together than the grip (the tips of teeth), the height counts by that share. The error is the
/// most height that counts so, when it is less than the grip.
pub(crate) fn shared(
    one: &[&Face],
    other: &[&Face],
    axes: Axes,
    jaws: &Reach,
) -> Result<Contact, f64> {
    let cells = cells(&seen(one, other, axes), jaws.ceiling);
    let mut levels: Vec<f64> = cells.iter().map(|c| c.height).collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup_by(|a, b| *a - *b < SAME);
    levels.retain(|h| *h > SAME);
    levels.reverse();
    let mut search = Search {
        cells: &cells,
        jaws,
        best: None,
        most: 0.0,
        floor: 0.0,
    };
    search.sample(&levels);
    search.among(&levels);
    search.best.ok_or(search.most)
}

/// The search for the largest height by length.
struct Search<'a> {
    cells: &'a [Cell],
    jaws: &'a Reach,
    best: Option<Contact>,
    /// The most height that counts, of the heights tried.
    most: f64,
    /// The best height by length is surely more than this.
    floor: f64,
}

impl Search<'_> {
    /// Tries a few of many heights, only to know how much the best one has at least.
    fn sample(&mut self, levels: &[f64]) {
        for height in levels.iter().step_by((levels.len() / SAMPLES).max(1)) {
            self.at(*height);
        }
        let best = self.best.take();
        self.floor = best.map_or(0.0, |b| b.height * b.length - 10.0 * SAME);
    }

    /// Tries the heights `levels`, the largest first. A lower height has all the places of a higher
    /// one, so none of them has more than the first height by the length of the last one: when that
    /// is not more than what is found already, none of them is tried.
    fn among(&mut self, levels: &[f64]) {
        let (Some(first), Some(last)) = (levels.first(), levels.last()) else {
            return;
        };
        if self.best.is_some() || self.floor > 0.0 {
            let (high, low) = (Runs::of(self.cells, *first), Runs::of(self.cells, *last));
            let length = low.at_most(&high, self.jaws) + 1e-9;
            if first * length < self.floor || self.no_more(*first, length) {
                return;
            }
        }
        if levels.len() == 1 {
            return self.at(*first);
        }
        let (high, low) = levels.split_at(levels.len() / 2);
        self.among(high);
        self.among(low);
    }

    /// Whether this is not more than what is found already.
    fn no_more(&self, height: f64, length: f64) -> bool {
        let area = self.best.as_ref().map(|b| b.height * b.length);
        area.is_some_and(|a| height * length <= a + SAME)
    }

    /// Tries one height.
    fn at(&mut self, height: f64) {
        let runs = Runs::of(self.cells, height);
        let Some([from, to]) = window(&runs, height, self.jaws) else {
            return;
        };
        let length = runs.within([from, to]);
        let counts = self.jaws.counts(height, length);
        self.most = self.most.max(counts);
        if !self.jaws.enough(counts) || self.no_more(height, length) {
            return;
        }
        let held = self.cells.iter().filter(|c| c.height >= height - SAME);
        let near = held.filter(|c| c.ends[1] > from + SAME && c.ends[0] < to - SAME);
        self.best = Some(Contact {
            height,
            length,
            middle: (from + to) / 2.0,
            top: near.map(|c| c.top).fold(f64::MIN, f64::max),
        });
    }
}

/// The places that have a height, as stretches with a gap between each two.
struct Runs {
    ends: Vec<[f64; 2]>,
    /// How long the stretches before each one are together, and at the end all of them.
    before: Vec<f64>,
}

impl Runs {
    fn of(cells: &[Cell], height: f64) -> Runs {
        let mut ends: Vec<[f64; 2]> = Vec::new();
        for c in cells.iter().filter(|c| c.height >= height - SAME) {
            match ends.last_mut() {
                Some(l) if c.ends[0] - l[1] < SAME => l[1] = c.ends[1],
                _ => ends.push(c.ends),
            }
        }
        let mut before = vec![0.0];
        let mut sum = 0.0;
        for r in &ends {
            sum += r[1] - r[0];
            before.push(sum);
        }
        Runs { ends, before }
    }

    /// How much of the stretches lies before the place `x`, without the gaps.
    fn until(&self, x: f64) -> f64 {
        let k = self.ends.partition_point(|r| r[1] <= x);
        let part = self.ends.get(k).map_or(0.0, |r| (x - r[0]).max(0.0));
        self.before.get(k).map_or(0.0, |b| b + part)
    }

    /// How much of the stretches lies between two places, without the gaps.
    fn within(&self, [from, to]: [f64; 2]) -> f64 {
        self.until(to) - self.until(from)
    }

    /// How far it is from the first to the last of them between two places.
    fn over(&self, [from, to]: [f64; 2]) -> f64 {
        let first = self.ends.partition_point(|r| r[1] <= from);
        let last = self.ends.partition_point(|r| r[0] < to);
        let inside = self.ends.get(first..last).unwrap_or_default();
        let (Some(a), Some(b)) = (inside.first(), inside.last()) else {
            return 0.0;
        };
        b[1].min(to) - a[0].max(from)
    }

    /// The most that lies between the ends of jaws `wide` wide: one end of the jaws is then at an
    /// end of a stretch.
    fn longest(&self, wide: f64) -> f64 {
        let starts = self.ends.iter().flat_map(|r| [r[0], r[1] - wide]);
        let long = starts.map(|s| self.within([s, s + wide]));
        long.fold(0.0, f64::max)
    }

    /// No height from that of `high` down to that of these stretches has more length between the
    /// ends of the jaws than this, where [`window`] puts them.
    fn at_most(&self, high: &Runs, jaws: &Reach) -> f64 {
        let longest = self.longest(jaws.wide);
        let spans = [self, high].map(|r| r.ends.first().zip(r.ends.last()));
        let [Some((a, b)), Some((c, d))] = spans else {
            return longest;
        };
        // The middle of the stretches lies between these two for all the heights.
        let middles = [(a[0] + d[1]) / 2.0, (c[0] + b[1]) / 2.0];
        let half = jaws.wide / 2.0;
        let always = [middles[1] - half, middles[0] + half];
        let least = if always[0] < always[1] {
            high.within(always)
        } else {
            0.0
        };
        // So much lies in the middle for each of them that the jaws surely stand there.
        if least >= jaws.min && least >= longest / 2.0 + SAME {
            return longest.min(self.within([middles[0] - half, middles[1] + half]));
        }
        longest
    }
}

/// Where the ends of the jaws stand for the stretches `runs`: in the middle of all of them, so that a
/// slot or a notch does not push the jaws to one end of the part. Only when less than half as much
/// lies there as at the best place, or too little to hold the part, do they stand at that one (the
/// nearest to the middle, when several are as good). None when the places between them reach over
/// less than the grip.
fn window(runs: &Runs, height: f64, jaws: &Reach) -> Option<[f64; 2]> {
    let (first, last) = (runs.ends.first()?[0], runs.ends.last()?[1]);
    let middle = (first + last) / 2.0;
    let holds = |w: [f64; 2]| runs.over(w) >= jaws.min - TOUCH;
    let centred = [middle - jaws.wide / 2.0, middle + jaws.wide / 2.0];
    if last - first <= jaws.wide {
        return Some(centred).filter(|w| holds(*w));
    }
    // At the best place, one end of the jaws is at an end of a stretch.
    let starts = runs.ends.iter().flatten().flat_map(|e| [*e, e - jaws.wide]);
    let mut best: Option<([f64; 2], f64)> = None;
    for start in starts.map(|s| s.clamp(first, last - jaws.wide)) {
        let w = [start, start + jaws.wide];
        let long = runs.within(w);
        let off = |w: [f64; 2]| (w[0] - centred[0]).abs();
        let better = best
            .is_none_or(|(b, most)| long > most + SAME || long > most - SAME && off(w) < off(b));
        if better && holds(w) {
            best = Some((w, long));
        }
    }
    let most = best.map_or(0.0, |(_, long)| long);
    let long = runs.within(centred);
    let enough = |long: f64| jaws.enough(jaws.counts(height, long));
    if holds(centred) && long >= most / 2.0 && (enough(long) || !enough(most)) {
        return Some(centred);
    }
    best.map(|(w, _)| w)
}

/// What both sides have in each piece of the length.
fn cells(sides: &[Vec<Flat>; 2], ceiling: f64) -> Vec<Cell> {
    let mut out = Vec::new();
    pieces(sides, |ends, [one, other]| {
        let (height, top) = both(&one, &other, ceiling);
        out.push(Cell { ends, height, top });
    });
    out
}

/// How much height both sides have all along a piece, below `ceiling`, and the top of it, from
/// their stretches at its two ends. No corner lies between the ends, so what two stretches share is
/// nowhere less than at one of them; the pairs are taken one by one, because one pair can end where
/// another begins. When a stretch splits in the piece, the lesser sum of the two ends counts.
fn both(one: &[Heights; 2], other: &[Heights; 2], ceiling: f64) -> (f64, f64) {
    let mut top = f64::MIN;
    let [a, b] = [0, 1].map(|end| {
        let (one, other) = (&one[end], &other[end]);
        let mut shares = Vec::new();
        for (p, q) in one.iter().flat_map(|p| other.iter().map(move |q| (p, q))) {
            let hi = p[1].min(q[1]).min(ceiling);
            let share = (hi - p[0].max(q[0])).max(0.0);
            if share > SAME {
                top = top.max(hi);
            }
            shares.push(share);
        }
        shares
    });
    let same = [one, other]
        .iter()
        .all(|side| side[0].len() == side[1].len());
    let height = if same {
        a.iter().zip(&b).map(|(p, q)| p.min(*q)).sum()
    } else {
        a.iter().sum::<f64>().min(b.iter().sum())
    };
    (height, top)
}

#[cfg(test)]
#[path = "soft_contact_tests.rs"]
mod tests;
