//! The bubble estimate of silicones and casting resins (CamCraftLabs#961), with answers worked by
//! hand. Provenance: our own tests.

use mold::bubbles::{Liquid, estimate, in_open_air};
use mold::bubbles_cli::run;

fn cli(line: &str) -> Result<String, String> {
    let args: Vec<String> = line.split_whitespace().map(String::from).collect();
    run(&args)
}

fn near(got: f64, want: f64) {
    assert!((got / want - 1.0).abs() < 0.002, "{got} is not {want}");
}

/// Mold Star 30: 12.5 Pa s, 1120 kg/m3, 45 min = 2700 s, 50 mm. By hand:
/// d^2 = 18 x 12.5 x 0.05 / (1120 x 9.80665 x 2700) = 11.25 / 29655310 = 3.7936e-7 m2.
#[test]
fn the_bubble_of_a_silicone_is_the_one_worked_by_hand() {
    let liquid = Liquid {
        viscosity_cp: 12500.0,
        pot_life_min: 45.0,
        density_g_cm3: 1.12,
    };
    let e = estimate(&liquid, 50.0).expect("slow");
    near(e.leaves_over_mm, 0.6159);
    // A free surface has 12 for 18: sqrt(2/3) of it. A gap has the 12 too.
    near(e.stays_under_mm, 0.5029);
    near(e.gap_mm, 0.5029);
    // Four times the depth, or a quarter of the time: twice the size.
    near(
        estimate(&liquid, 200.0).expect("slow").leaves_over_mm,
        1.2318,
    );
}

/// From the cited laws and not from 18 and 12: at the speed that just crosses the depth in the pot
/// life, the drag (6 pi mu R u, or 4 pi mu R u on a clean bubble) carries the lift of the sphere,
/// and the plates' speed profile g y (w - y) / (2 nu), summed over the gap, has that speed as mean.
#[test]
fn the_sizes_balance_the_drag_and_the_flow_of_the_sources() {
    use std::f64::consts::PI;
    let (mu, rho, g, speed) = (12.5, 1120.0, 9.80665, 0.05 / 2700.0);
    let liquid = Liquid {
        viscosity_cp: 12500.0,
        pot_life_min: 45.0,
        density_g_cm3: 1.12,
    };
    let e = estimate(&liquid, 50.0).expect("slow");
    for (mm, factor) in [(e.leaves_over_mm, 6.0), (e.stays_under_mm, 4.0)] {
        let r = mm / 2000.0;
        near(
            factor * PI * mu * r * speed,
            4.0 / 3.0 * PI * r.powi(3) * rho * g,
        );
    }
    let (w, n) = (e.gap_mm / 1000.0, 1000);
    let at = |i: i32| w * (f64::from(i) + 0.5) / f64::from(n);
    let sum: f64 = (0..n)
        .map(|i| g * rho * at(i) * (w - at(i)) / (2.0 * mu))
        .sum();
    near(sum / f64::from(n), speed);
}

#[test]
fn a_liquid_like_water_is_refused() {
    let water = Liquid {
        viscosity_cp: 1.0,
        pot_life_min: 1.0,
        density_g_cm3: 1.0,
    };
    assert_eq!(estimate(&water, 1000.0), None);
    let e = cli("--depth 1000 --viscosity 1 --pot-life 1 --density 1").expect_err("too thin");
    assert!(e.contains("too fast"), "{e}");
}

/// At seven atmospheres above the open air the volume is an eighth, so the diameter is a half.
#[test]
fn a_bubble_under_pressure_is_larger_in_open_air() {
    near(in_open_air(0.5, 7.0 * 1.01325), 1.0);
    near(in_open_air(0.5, 0.0), 0.5);
    let text = cli("--silicone mold-star-30 --depth 50 --pressure 7.09275").expect("runs");
    assert!(text.contains("are 1.01 mm and 1.23 mm"), "{text}");
}

#[test]
fn the_table_gives_the_values_with_their_page() {
    let text = cli("--silicone mold-star-30 --depth 50").expect("runs");
    for want in [
        "Mold Star 30",
        "12500 cP, pot life 45 min, 1.12 g/cm3",
        "PDF p. 1",
        "smaller than about 0.50 mm",
        "larger than about 0.62 mm",
        // The width is for this gap only: liquid that stands over a gap pushes too.
        "gap that starts at the surface of the liquid and is narrower than about 0.50 mm",
        "a narrower gap can fill",
    ] {
        assert!(text.contains(want), "no {want:?} in {text}");
    }
    assert!(!text.contains("above the atmosphere") && !text.contains('{'));
    // The fast grade keeps larger bubbles: sqrt(45 x 1.12 / (6 x 1.18)) = 2.668 times.
    let fast = cli("--silicone mold-star-16-fast --depth 50").expect("runs");
    assert!(fast.contains("larger than about 1.64 mm"), "{fast}");
}

/// The BBDINO 30A of the issue: the label gives the time and a density, and no viscosity.
#[test]
fn a_missing_value_is_named_and_can_be_typed() {
    let e = cli("--depth 50 --pot-life 30 --density 1.08").expect_err("no viscosity");
    assert!(e.contains("Give --viscosity"), "{e}");
    assert!(!e.contains("--pot-life") && !e.contains("--density"), "{e}");
    // The row of the whole Mold Star family has a pot life only.
    let e = cli("--silicone mold-star --depth 50").expect_err("a family");
    assert!(e.contains("Give --viscosity, --density"), "{e}");
    // A typed value goes before the table's, and both sources are named.
    let text = cli("--silicone mold-star-30 --pot-life 20 --depth 50").expect("runs");
    assert!(
        text.contains("pot life 20 min") && text.contains("your value"),
        "{text}"
    );
    assert!(text.contains("PDF p. 1"), "{text}");
}

#[test]
fn json_has_the_numbers_and_a_wrong_option_is_an_error() {
    let text = cli("--silicone mold-star-30 --depth 50 --format json").expect("runs");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    near(v["leaves_over_mm"].as_f64().expect("number"), 0.6159);
    assert_eq!(v["viscosity_cp"], 12500.0);
    for wrong in [
        "",
        "--silicone mold-star-30",
        "--silicone nope --depth 50",
        "--silicone mold-star-30 --depth 0",
        "--silicone mold-star-30 --depth nan",
        "--silicone mold-star-30 --depth 50 --pressure -1",
        "--silicone mold-star-30 --depth 50 --format xml",
        "--silicone mold-star-30 --depth 50 part.step",
    ] {
        let e = cli(wrong).expect_err(wrong);
        assert!(!e.is_empty() && !e.contains('{'), "{wrong}: {e}");
    }
}
