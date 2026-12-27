//! One tip against two (CamCraftLabs#1440): a gear with an odd number of teeth has the tip of one
//! tooth on one soft jaw, half way between the tips of two teeth on the other. Nothing of the two
//! sides lies opposite each other, and still the part does not turn: the one tip presses between
//! the two, and each of these takes half of the force. Only for tips of the same width, as the teeth
//! of a gear are. Whether the part is solid between the three, so that it does not bend there, is
//! for `soft_body` to say.
//! Provenance: our own geometry; the balance of three parallel forces is school mechanics.

use crate::brep::Face;
use crate::jaws_geo::TOUCH;
use crate::outline::FACING;
use crate::soft_body::Three;
use crate::soft_contact::{Contact, Reach};
use crate::soft_places::{Axes, Flat, SAME, pieces, seen};

/// A stretch along the jaws that a side has with no gap in it, and the band of heights that it has
/// at every place of it.
struct Tip {
    ends: [f64; 2],
    band: [f64; 2],
}

impl Tip {
    fn length(&self) -> f64 {
        self.ends[1] - self.ends[0]
    }

    fn middle(&self) -> f64 {
        (self.ends[0] + self.ends[1]) / 2.0
    }
}

/// What the jaws touch when one side has a single tip, and the other side has two of the same width
/// with the tip half way between them. The height is what all three tips have in one band, and the
/// length is that of the jaw that touches less. With it comes where the three tips are. The error is
/// the height that counts, when it is less than the grip, and 0 when the tips do not lie so.
pub(crate) fn between(
    one: &[&Face],
    other: &[&Face],
    axes: Axes,
    jaws: &Reach,
) -> Result<(Contact, Three), f64> {
    let sides = seen(one, other, axes).map(tips);
    let (tip, a, b, first) = match &sides {
        [one, two] if one.len() == 1 && two.len() == 2 => (&one[0], &two[0], &two[1], true),
        [two, one] if one.len() == 1 && two.len() == 2 => (&one[0], &two[0], &two[1], false),
        _ => return Err(0.0),
    };
    // The point half way between the two lies on the tip, and the tip lies in the gap between them.
    let half = (a.middle() + b.middle()) / 2.0;
    let on_tip = tip.ends[0] < half && half < tip.ends[1];
    let in_gap = a.ends[1] < tip.ends[0] + SAME && tip.ends[1] < b.ends[0] + SAME;
    let apart = b.middle() - a.middle() >= jaws.min - TOUCH;
    // A tip that leans as far as jaws still press on it looks narrower by this.
    let lengths = [tip.length(), a.length(), b.length()];
    let least = lengths.into_iter().fold(f64::MAX, f64::min);
    let most = lengths.into_iter().fold(0.0, f64::max);
    let alike = least >= most * FACING - TOUCH;
    if !(alike && on_tip && in_gap && apart && b.ends[1] - a.ends[0] <= jaws.wide) {
        return Err(0.0);
    }
    let bands = [tip.band, a.band, b.band];
    let low = bands.iter().map(|z| z[0]).fold(f64::MIN, f64::max);
    let top = bands.iter().map(|z| z[1]).fold(jaws.ceiling, f64::min);
    let height = (top - low).max(0.0);
    let length = tip.length().min(a.length() + b.length());
    let counts = jaws.counts(height, length);
    if !jaws.enough(counts) {
        return Err(counts);
    }
    let contact = Contact {
        height,
        length,
        middle: half,
        top,
    };
    let three = Three {
        tip: tip.middle(),
        two: [a.middle(), b.middle()],
        wide: most,
        first,
    };
    Ok((contact, three))
}

/// The tips of a side, from one end of the jaws to the other.
fn tips(side: Vec<Flat>) -> Vec<Tip> {
    let mut out: Vec<Tip> = Vec::new();
    let mut open = false;
    pieces(&[side], |ends, [at]| {
        // The tallest stretch at each end of the piece: with two bands, the taller one is held.
        let tall = |z: &&[f64; 2], w: &&[f64; 2]| (z[1] - z[0]).total_cmp(&(w[1] - w[0]));
        let [Some(a), Some(b)] = at.each_ref().map(|z| z.iter().max_by(tall)) else {
            open = false;
            return;
        };
        let band = [a[0].max(b[0]), a[1].min(b[1])];
        match out.last_mut().filter(|_| open) {
            Some(t) => {
                t.ends[1] = ends[1];
                t.band = [t.band[0].max(band[0]), t.band[1].min(band[1])];
            }
            None => out.push(Tip { ends, band }),
        }
        open = true;
    });
    out
}

#[cfg(test)]
#[path = "soft_tips_tests.rs"]
mod tests;
