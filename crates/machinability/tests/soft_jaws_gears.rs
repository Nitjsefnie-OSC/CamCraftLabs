//! The soft jaws on gears (CamCraftLabs#1440). With an even number of teeth two tips lie opposite
//! two. With an odd number the tip of one tooth lies half way between the tips of two teeth, which
//! holds the gear too: the one tip presses between the two. The numbers expected here come from the
//! circle of the tips, not from the code under test.

#[path = "common/shapes.rs"]
mod shapes;

use machinability::Settings;
use machinability::brep::Brep;
use machinability::geom::unit;
use machinability::jaws::{self, JawType, Jaws, Refusal, Sizes};
use machinability::plan::{Hold, Setup};
use shapes::{P, Shape, Z, band, down, up};
use std::f64::consts::{PI, TAU};

/// How thick the gears are.
const THICK: f64 = 15.0;
/// Half the width of the tip of a tooth, in modules along the pitch circle.
const TIP: f64 = 0.35;

/// A gear with straight flanks: `teeth` teeth of the module `m`, `thick` thick. The tip of each
/// tooth is flat, or round with a mesh of four pieces.
fn gear(teeth: usize, m: f64, thick: f64, round: bool) -> Brep {
    let r = m * teeth as f64 / 2.0;
    let point = |k: usize, radius: f64, wide: f64| -> P {
        let (sin, cos) = (k as f64 * TAU / teeth as f64 + wide * m / r).sin_cos();
        [radius * cos, radius * sin]
    };
    let steps = if round { 4 } else { 1 };
    let mut s = Shape::default();
    let mut outline: Vec<P> = Vec::new();
    for k in 0..teeth {
        let foot = [-1.1, 1.1].map(|w| point(k, r - 1.25 * m, w));
        let tip: Vec<P> = (0..=steps)
            .map(|i| point(k, r + m, TIP * (2.0 * i as f64 / steps as f64 - 1.0)))
            .collect();
        let next = point((k + 1) % teeth, r - 1.25 * m, -1.1);
        for wall in [[foot[0], tip[0]], [tip[steps], foot[1]], [foot[1], next]] {
            flat(&mut s, wall, thick);
        }
        if round {
            s.round(r + m, band(&tip, &tip, 0.0, thick));
        } else {
            flat(&mut s, [tip[0], tip[1]], thick);
        }
        outline.push(foot[0]);
        outline.extend(tip);
        outline.push(foot[1]);
    }
    let fan = |i: usize| [[0.0, 0.0], outline[i], outline[(i + 1) % outline.len()]];
    let all = 0..outline.len();
    let bottom = all.clone().map(|i| down(&fan(i), 0.0)).collect();
    s.plane([0.0, 0.0, -1.0], bottom);
    s.plane(Z, all.map(|i| up(&fan(i), thick)).collect());
    s.done()
}

/// An upright flat wall over the line from `a` to `b`, which runs counterclockwise.
fn flat(s: &mut Shape, [a, b]: [P; 2], thick: f64) {
    let out = unit([b[1] - a[1], a[0] - b[0], 0.0]);
    s.plane(out, band(&[a, b], &[a, b], 0.0, thick));
}

fn place(b: &Brep) -> Result<Jaws, Refusal> {
    let setup = Setup {
        side: "here".into(),
        direction: Z,
        faces: vec![],
        hold: Hold::None,
    };
    let sizes = Sizes::load().expect("the 4 in jaw sizes");
    let s = Settings::default();
    jaws::place(b, (&setup, &[]), JawType::Soft, &s, &sizes)
}

/// How far the jaws open for a gear with an odd number of teeth, and how wide its one tip is: the
/// flat over the tip, and the inner corners of the two tips on the other side.
fn odd(teeth: usize, m: f64) -> (f64, f64) {
    let r = m * teeth as f64 / 2.0;
    let half = TIP * m / r;
    let open = (r + m) * (half.cos() + (PI / teeth as f64 - half).cos());
    (open, 2.0 * (r + m) * half.sin())
}

#[test]
fn a_gear_with_an_odd_number_of_teeth_is_held_by_three_tips() {
    let vise = Settings::default().vise_width;
    let (mut held, mut wide) = (0, 0);
    for m in [2.0, 3.0, 4.0, 5.0, 6.0] {
        for teeth in (9..=23).step_by(2) {
            let what = format!("{teeth} teeth of module {m}");
            let b = gear(teeth, m, THICK, false);
            let (open, tip) = odd(teeth, m);
            if open > vise {
                let e = place(&b).expect_err(&what);
                let same = matches!(e, Refusal::Wide { gap, .. } if (gap - open).abs() < 1e-6);
                assert!(same, "{what}: {e:?}, not {open}");
                wide += 1;
                continue;
            }
            let j = place(&b).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert!((j.grip_height - THICK).abs() < 1e-6, "{what}: {j:?}");
            // The two tips are longer together than the one, so its length is named.
            let long = j.grip_length;
            assert!((long - tip).abs() < 1e-6, "{what}: {long}, not {tip}");
            assert_eq!(j.faces.len(), 3, "{what}: three tips");
            assert!(jaws::overlap(&b, &j).is_none(), "{what}: the jaws clear it");
            held += 1;
        }
    }
    // Only those that are wider than the vise opens are refused.
    assert_eq!((held, wide), (33, 7));
}

#[test]
fn a_gear_with_an_even_number_of_teeth_is_held_by_four_tips() {
    for m in [2.0, 3.0, 4.0] {
        for teeth in (10..=22).step_by(2) {
            let what = format!("{teeth} teeth of module {m}");
            let b = gear(teeth, m, THICK, false);
            let j = place(&b).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert!((j.grip_height - THICK).abs() < 1e-6, "{what}: {j:?}");
            assert_eq!(j.faces.len(), 4, "{what}: four tips");
        }
    }
}

/// The tips of a real gear are round.
#[test]
fn round_tips_hold_too() {
    for teeth in 9..=23 {
        let b = gear(teeth, 4.0, THICK, true);
        let j = place(&b).unwrap_or_else(|e| panic!("{teeth} teeth: {e:?}"));
        assert!((j.grip_height - THICK).abs() < 1e-6, "{teeth}: {j:?}");
        assert_eq!(j.faces.len(), 4 - teeth % 2, "{teeth} teeth");
    }
}

/// A thin gear touches the jaws over too little height, with an odd number of teeth as with an even
/// one.
#[test]
fn a_thin_gear_is_refused() {
    for teeth in [13, 14] {
        match place(&gear(teeth, 4.0, 2.0, false)) {
            Err(Refusal::LowGrip { grip, .. }) => assert!((grip - 2.0).abs() < 1e-3, "{grip}"),
            other => panic!("{teeth} teeth: {other:?}"),
        }
    }
}

/// No gear: the base of a channel, 34 mm wide, on one jaw, and the thin ends of its two legs, 0.5
/// and 1.5 mm wide, on the other. The legs would bend, so it stays refused, with the true reason:
/// the two jaws do not press opposite each other.
#[test]
fn a_channel_is_not_held_like_a_gear() {
    let path = format!(
        "{}/../../data/machinability/parts/sheet_bracket.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let s = Settings::default();
    let (b, a) = machinability::analyze_with_brep(&path, &s).expect("analyze");
    let (p, later) = a.setup_plan.split_first().expect("a setup");
    let sizes = Sizes::load().expect("the 4 in jaw sizes");
    let e = jaws::place(&b, (p, later), JawType::Soft, &s, &sizes).expect_err("refused");
    assert_eq!(e, Refusal::Apart { min: s.min_grip });
}
