//! `soft_body` on single cuts, given as closed outlines: the one tip is at the top, at (0, 40), and
//! the two others at (-12, 0) and (12, 0), each 4 mm wide. The way between them leans 17 degrees.

use super::{Line, P, Three, cut_is_solid};

const GAP: f64 = 40.0;

/// Whether the part with these outlines, the holes after the outer one, is solid.
fn solid(outlines: &[&[P]]) -> bool {
    let three = Three {
        tip: 0.0,
        two: [-12.0, 12.0],
        wide: 4.0,
        first: true,
    };
    let around = |o: &&[P]| -> Vec<Line> {
        let next = o.iter().cycle().skip(1);
        o.iter().zip(next).map(|(a, b)| [*a, *b]).collect()
    };
    let lines: Vec<Line> = outlines.iter().flat_map(around).collect();
    cut_is_solid(&lines, &three, GAP)
}

/// A block with the three tips on it, and a space `deep` deep between the two.
fn block(deep: f64) -> Vec<P> {
    let (y, z) = (deep, GAP - 4.0);
    let left = [
        [-20.0, z],
        [-20.0, 4.0],
        [-14.0, 0.0],
        [-10.0, 0.0],
        [-6.0, y],
    ];
    let right = [[6.0, y], [10.0, 0.0], [14.0, 0.0], [20.0, 4.0], [20.0, z]];
    let top = [[4.0, z], [2.0, GAP], [-2.0, GAP], [-4.0, z]];
    [&left[..], &right, &top].concat()
}

/// A box round (`x`, `y`), `w` by `h`.
fn hole([x, y]: P, [w, h]: P) -> [P; 4] {
    let (a, b) = (w / 2.0, h / 2.0);
    [
        [x - a, y - b],
        [x - a, y + b],
        [x + a, y + b],
        [x + a, y - b],
    ]
}

/// A sheet `t` thick along a line, as one outline.
fn sheet(line: &[P], t: f64) -> Vec<P> {
    let over = line.iter().rev().map(|p| [p[0], p[1] + t]);
    line.iter().copied().chain(over).collect()
}

#[test]
fn a_block_is_solid() {
    assert!(solid(&[&block(5.0)]));
    assert!(solid(&[&block(13.0)]), "less than a third of the way");
    assert!(!solid(&[&block(14.0)]), "legs, and not teeth");
}

/// A hole is allowed when the material round it is as thick as the hole is wide, on every side.
#[test]
fn a_hole_needs_thick_walls() {
    let b = block(5.0);
    assert!(solid(&[&b, &hole([0.0, 20.0], [6.0, 6.0])]));
    for (what, h) in [
        ("a slot across", hole([0.0, 20.0], [30.0, 3.0])),
        ("a slot along", hole([0.0, 20.0], [3.0, 24.0])),
        ("a big window", hole([0.0, 20.0], [24.0, 24.0])),
        (
            "near the space between the teeth",
            hole([0.0, 9.0], [6.0, 6.0]),
        ),
    ] {
        assert!(!solid(&[&b, &h]), "{what}");
    }
    let two = [
        hole([-3.0, 20.0], [4.0, 4.0]),
        hole([3.0, 20.0], [4.0, 4.0]),
    ];
    assert!(
        !solid(&[&b, &two[0], &two[1]]),
        "a thin wall between two holes"
    );
    // Beside the triangle of the three tips no force passes.
    assert!(solid(&[&b, &hole([16.0, 30.0], [6.0, 6.0])]));
}

/// Steep, so that the lean alone does not refuse them.
#[test]
fn steep_sheets_and_frames_are_not_solid() {
    for t in [0.5, 1.5, 3.0, 6.0] {
        let y = GAP - t;
        let hat = [
            [-14.0, 0.0],
            [-10.0, 0.0],
            [-2.0, y],
            [2.0, y],
            [10.0, 0.0],
            [14.0, 0.0],
        ];
        assert!(!solid(&[&sheet(&hat, t)]), "hat, sheet {t}");
        let wave: Vec<P> = (-28..=28)
            .map(|i| f64::from(i) / 2.0)
            .map(|x| [x, y * (1.0 + (std::f64::consts::PI * x / 12.0).cos()) / 2.0])
            .collect();
        assert!(!solid(&[&sheet(&wave, t)]), "wave, sheet {t}");
        let (a, b) = (12.0 - t / 2.0, 12.0 + t / 2.0);
        let channel = [
            [-b, 0.0],
            [-a, 0.0],
            [-a, y],
            [a, y],
            [a, 0.0],
            [b, 0.0],
            [b, GAP],
            [-b, GAP],
        ];
        assert!(!solid(&[&channel]), "channel, sheet {t}");
    }
    // Two legs that run straight along the ways of the force, with and without a bar across.
    let legs = [
        [-14.0, 0.0],
        [-10.0, 0.0],
        [0.0, 33.0],
        [10.0, 0.0],
        [14.0, 0.0],
        [2.0, GAP],
        [-2.0, GAP],
    ];
    assert!(!solid(&[&legs]), "two legs");
    let frame = [[-14.0, 0.0], [14.0, 0.0], [2.0, GAP], [-2.0, GAP]];
    assert!(solid(&[&frame]), "a solid triangle");
    let window = [[-8.0, 3.0], [0.0, 30.0], [8.0, 3.0]];
    assert!(!solid(&[&frame, &window]), "a triangle of thin bars");
}

/// A saw cut from the outside through half of the block, and a block in two halves.
#[test]
fn a_split_block_is_not_solid() {
    let mut split = block(5.0);
    split.splice(5..5, [[-0.5, 5.0], [-0.5, 25.0], [0.5, 25.0], [0.5, 5.0]]);
    assert!(!solid(&[&split]));
    let low = [[-20.0, 0.0], [20.0, 0.0], [20.0, 19.5], [-20.0, 19.5]];
    let high = [[-20.0, 20.5], [20.0, 20.5], [20.0, GAP], [-20.0, GAP]];
    assert!(!solid(&[&low, &high]));
}

/// An outline with a piece missing is not known to be solid.
#[test]
fn an_open_outline_is_not_solid() {
    let three = Three {
        tip: 0.0,
        two: [-12.0, 12.0],
        wide: 4.0,
        first: true,
    };
    assert!(!cut_is_solid(&[], &three, GAP));
    let only_top: Line = [[2.0, GAP], [-2.0, GAP]];
    assert!(!cut_is_solid(&[only_top], &three, GAP));
}
