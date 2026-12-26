//! MOLD-WALL-UNIFORM rows of steps near each other, or on arms of unequal height: one row for each
//! step, with walls that an arm has and the heights of the arms it counts (CamCraftLabs#1352).
//! Provenance: our own test parts.

use std::collections::BTreeSet;

#[path = "support/ribbed_plate.rs"]
#[allow(dead_code)]
mod ribbed_plate;
#[path = "support/stepped_arms.rs"]
mod stepped_arms;
use stepped_arms::{Arms, Ramp, Row};

/// Item 1: two steps with 3 mm of flat between them, low on one arm, are two rows with places.
#[test]
fn two_steps_near_each_other_are_one_row_each() {
    let part = Arms {
        wall: 2.0,
        width: 10.0,
        long: 11.0,
        start: 20.0,
    };
    for low in 0..5 {
        let arm = |k: usize| {
            let h = if k == low { 0.26 } else { 0.4 };
            vec![(3.0, 0.4, h), (6.4, 0.4, h)]
        };
        let rows = part.rows(&(0..5).map(arm).collect::<Vec<_>>());
        assert_eq!(rows.len(), 2, "{low}: {rows:#?}");
        let high: BTreeSet<usize> = (0..5).filter(|&k| k != low).collect();
        for walls in ["from 2.40 to 2.00 mm", "from 2.80 to 2.40 mm"] {
            let row = rows.iter().find(|r| r.0.contains(walls));
            let (what, on) = row.unwrap_or_else(|| panic!("{walls}: {rows:#?}"));
            assert!(what.contains("found at 4 places"), "{what}");
            assert_eq!(on, &high, "{what}");
        }
    }
}

/// A lower step at two places keeps its row where the largest step of the group is the upper one of a
/// single arm, and the lower step of that arm is named too.
#[test]
fn a_step_at_two_places_keeps_its_row_beside_a_larger_one() {
    let part = Arms {
        wall: 2.3,
        width: 13.6,
        long: 18.0,
        start: 25.0,
    };
    for slope in [1.02, 1.3] {
        let arm = |[low, high]: [f64; 2]| {
            let up = 5.0 + slope * low + 2.5;
            vec![(5.0, slope * low, low), (up, slope * high, high)]
        };
        let rows = part.rows(&[[0.40, 0.20], [0.45, 0.50], [0.30, 0.40]].map(arm));
        let row = rows.iter().find(|r| r.0.contains("places"));
        let (what, on) = row.unwrap_or_else(|| panic!("{slope}: {rows:#?}"));
        assert!(what.contains("from 2.75 to 2.30 mm"), "{slope}: {rows:#?}");
        assert!(what.contains("of 0.40 to 0.45 mm is found at 2 places"));
        assert_eq!(on, &BTreeSet::from([0, 1]), "{slope}: {what}");
        // The two upper steps are a row each, or one row with places: that hangs on the last bits of
        // a distance, and both are right.
        let both = "of 0.40 to 0.50 mm is found at 2 places";
        for (walls, k) in [("from 3.25 to 2.75 mm", 1), ("from 3.00 to 2.60 mm", 2)] {
            let of = |r: &&Row| r.0.contains(walls) || r.0.contains(both);
            let there = rows.iter().filter(of).any(|r| r.1.contains(&k));
            assert!(there, "{slope}, {walls}: {rows:#?}");
        }
    }
}

/// Item 2: a row with places shows walls that an arm has.
#[test]
fn a_row_with_places_shows_walls_of_an_arm() {
    let heights = [0.377, 0.270, 0.356, 0.331, 0.471, 0.207];
    for width in [7.0, 8.05, 8.5, 12.0] {
        let part = Arms {
            wall: 2.0,
            width,
            long: 10.0,
            start: 11.97,
        };
        let rows = part.one_ramp(0.6, &heights);
        let places: Vec<_> = rows.iter().filter(|r| r.0.contains("places")).collect();
        assert!(!places.is_empty(), "{width} mm: {rows:#?}");
        for (what, _) in places {
            let of = |h: &f64| what.contains(&format!("from {:.2} to 2.00 mm", 2.0 + h));
            assert!(heights.iter().any(of), "{width} mm: {rows:#?}");
        }
    }
}

/// Item 3: the range goes up to the height of each arm that is counted.
#[test]
fn the_range_holds_the_height_of_each_counted_arm() {
    let part = Arms {
        wall: 3.0,
        width: 4.0,
        long: 10.0,
        start: 30.0,
    };
    let rows = part.one_ramp(0.6, &[0.55, 0.38, 0.53, 0.41, 0.34, 0.38]);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    let (what, on) = &rows[0];
    assert!(what.contains("from 3.55 to 3.00 mm"), "{what}");
    let places = "A like step of 0.41 to 0.55 mm is found at 3 places";
    assert!(what.contains(places), "{what}");
    assert_eq!(on, &BTreeSet::from([0, 2, 3]));
}

/// Item 4: a step with one arm at exactly the tolerance is one row.
#[test]
fn an_arm_at_the_limit_gives_no_second_row() {
    let part = Arms {
        wall: 3.0,
        width: 8.0,
        long: 10.0,
        start: 20.0,
    };
    for low in 0..4 {
        let heights: Vec<f64> = (0..4).map(|k| if k == low { 0.4 } else { 0.55 }).collect();
        let rows = part.one_ramp(0.4, &heights);
        assert_eq!(rows.len(), 1, "{low}: {rows:#?}");
        assert!(rows[0].0.contains("of 0.40 to 0.55 mm is found at 4"));
    }
}

/// Two samples that are measured from two faces have their own distance: the drafted sides of the mold
/// half read squarely, and the distance along one flat side was then 0.00 mm.
#[test]
fn samples_over_two_faces_keep_their_distance() {
    let path = format!(
        "{}/../../data/mold/make/draft-tormach.halves.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let c = mold::check_file(&path, &mold::Settings::default()).expect("the halves check");
    let all = c.report.findings.iter().map(|f| &f.what);
    let rows: Vec<&String> = all.filter(|w| w.contains("the wall goes from")).collect();
    let row = rows.iter().find(|w| w.contains("from 40.43 to 1.02 mm"));
    let row = row.unwrap_or_else(|| panic!("{rows:#?}"));
    assert!(row.contains("within 29.70 mm"), "{row}");
    assert!(!rows.iter().any(|w| w.contains("within 0.00 mm")));
}

/// A small generator with no dependency (a linear congruential one): a number from `lo` to `hi`.
struct Random(u64);

impl Random {
    fn from(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005);
        self.0 = self.0.wrapping_add(1442695040888963407);
        lo + (hi - lo) * ((self.0 >> 33) as f64 / (1u64 << 31) as f64)
    }
}

/// The thicker and the thinner wall that the text of a row names.
fn walls(what: &str) -> [f64; 2] {
    let of = what.split_once("goes from ").expect("the walls").1;
    let (thick, rest) = of.split_once(" to ").expect("two walls");
    let thin = rest.split_once(" mm").expect("a wall").0;
    [thick, thin].map(|t| t.parse().expect("a number"))
}

/// The numbers of a part: its rows; the rows that name a wall which none of their arms has, with
/// places and without; the arms with a step over the tolerance that no row marks; the arms without one
/// that a row marks; and the steps that no row names on their arm. With the rows.
fn line(part: &Arms, arms: &[Vec<Ramp>]) -> ([usize; 6], Vec<Row>) {
    let rows: Vec<Row> = part.rows(arms);
    let steps = |arm: &Vec<Ramp>| {
        let mut thin = part.wall;
        let mut all = Vec::new();
        for r in arm {
            all.push([thin + r.2, thin]);
            thin += r.2;
        }
        all
    };
    let over = |s: &[f64; 2]| s[0] - s[1] > 0.1 + 0.1 * s[1] + 1e-6;
    // Two ramps near each other can read as one step, and a sample can stand on a ramp.
    let has = |k: &usize, [thick, thin]: [f64; 2]| {
        let top = part.wall + arms[*k].iter().map(|r| r.2).sum::<f64>();
        thick <= top + 0.011 && thin >= part.wall - 0.011
    };
    let named = |r: &Row| r.1.iter().any(|k| has(k, walls(&r.0)));
    let odd = |places: bool| {
        let rows = rows.iter().filter(|r| r.0.contains("places") == places);
        rows.filter(|r| !named(r)).count()
    };
    let mut out = [rows.len(), odd(true), odd(false), 0, 0, 0];
    for (k, arm) in arms.iter().enumerate() {
        let on: Vec<&Row> = rows.iter().filter(|r| r.1.contains(&k)).collect();
        let high: Vec<_> = steps(arm).into_iter().filter(over).collect();
        out[3] += usize::from(!high.is_empty() && on.is_empty());
        out[4] += usize::from(high.is_empty() && !on.is_empty());
        // The walls of a row are those of one of its arms, so on another arm they can be a little
        // off: the step is named when the row's walls share the most of it.
        let shares = |r: &&Row, s: &[f64; 2]| {
            let [thick, thin] = walls(&r.0);
            thick.min(s[0]) - thin.max(s[1]) > 0.5 * (s[0] - s[1])
        };
        out[5] += high
            .iter()
            .filter(|s| !on.iter().any(|r| shares(r, s)))
            .count();
    }
    (out, rows)
}

/// The numbers of `line` and the rows over many parts, for a comparison of two versions of the check.
/// It asks only that each row names walls that one of its arms has.
#[test]
#[ignore = "a sweep for a comparison: run it in a release build with --nocapture"]
fn sweep() {
    let mut parts: Vec<(usize, String, Arms, Vec<Vec<Ramp>>)> = Vec::new();
    for (n, wall) in [(4, 2.0), (5, 2.0), (6, 2.0), (5, 3.0)] {
        for width in [6.0, 10.0, 14.0] {
            for flat in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0] {
                for low in 0..n {
                    let part = Arms {
                        wall,
                        width,
                        long: 8.0 + flat,
                        start: width + 10.0,
                    };
                    let (a, b) = (0.15 + 0.125 * wall, 0.06 + 0.1 * wall);
                    let arm = |k: usize| {
                        let h = if k == low { b } else { a };
                        vec![(3.0, 0.4, h), (3.4 + flat, 0.4, h)]
                    };
                    let name = format!("near {n} {wall} {width} {flat} {low}");
                    parts.push((0, name, part, (0..n).map(arm).collect()));
                }
            }
        }
    }
    let mut random = Random(1352);
    for k in 0..800 {
        let n = random.from(3.0, 8.999) as usize;
        let part = Arms {
            wall: if k % 2 == 0 { 2.0 } else { 3.0 },
            width: random.from(4.0, 14.0),
            long: 14.0,
            start: random.from(20.0, 30.0),
        };
        let ramp = [0.4, 0.6, 0.8][k % 3];
        let two = k >= 400;
        let flat = random.from(1.5, 6.0);
        let tolerance = 0.1 + 0.1 * part.wall;
        let mut arm = |_| {
            let mut h = || random.from(0.6 * tolerance, 1.8 * tolerance);
            let mut all = vec![(2.0, ramp, h())];
            if two {
                all.push((2.0 + ramp + flat, ramp, h()));
            }
            all
        };
        let arms: Vec<_> = (0..n).map(&mut arm).collect();
        parts.push((1 + usize::from(two), format!("random {k}"), part, arms));
    }
    // Two ramps that are about as long as they are high, with a short flat between them.
    for k in 0..400 {
        let n = random.from(3.0, 6.999) as usize;
        let part = Arms {
            wall: random.from(1.8, 3.2),
            width: random.from(8.0, 14.0),
            long: 18.0,
            start: random.from(20.0, 30.0),
        };
        let (slope, flat) = (random.from(1.02, 1.6), random.from(2.0, 4.0));
        let tolerance = 0.1 + 0.1 * part.wall;
        let mut arm = |_| {
            let mut h = || random.from(0.6 * tolerance, 1.8 * tolerance);
            let (low, high) = (h(), h());
            let up = 5.0 + slope * low + flat;
            vec![(5.0, slope * low, low), (up, slope * high, high)]
        };
        let arms: Vec<_> = (0..n).map(&mut arm).collect();
        parts.push((3, format!("random steep {k}"), part, arms));
    }
    // Every eighth part to a thread, so that each has parts of all kinds.
    let lines: Vec<Vec<([usize; 6], Vec<Row>)>> = std::thread::scope(|s| {
        let parts = &parts;
        let job = |t: usize| {
            let own = parts.iter().skip(t).step_by(8);
            s.spawn(move || own.map(|p| line(&p.2, &p.3)).collect())
        };
        let jobs: Vec<_> = (0..8).map(job).collect();
        let done = jobs.into_iter().map(|j| j.join().expect("the lines"));
        done.collect()
    });
    let mut sums = [[0; 6]; 4];
    for (i, (kind, name, part, arms)) in parts.iter().enumerate() {
        let (of, rows) = &lines[i % 8][i / 8];
        println!("{name} {of:?}");
        println!("  arms {} x {:.2}: {arms:.2?}", part.wall, part.width);
        for (what, on) in rows {
            println!("  row {on:?} {what}");
        }
        for (sum, x) in sums[*kind].iter_mut().zip(of) {
            *sum += x;
        }
    }
    println!("[rows, odd walls with places, odd walls, unmarked, wrongly marked, not named]");
    let kinds = ["near", "one ramp", "two ramps", "two steep ramps"];
    for (kind, sum) in kinds.iter().zip(sums) {
        println!("SUM {kind}: {sum:?}");
        assert_eq!(sum[1..3], [0, 0], "{kind}: walls that no arm has");
    }
}
