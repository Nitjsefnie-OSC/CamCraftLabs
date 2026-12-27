//! The small bubbles that stay in a silicone or a casting resin (CamCraftLabs#961): which size
//! rises out of the poured depth before the pot life ends, and how narrow a gap the liquid still
//! runs down through from its surface in that time. An estimate for one Newtonian liquid of constant viscosity, not
//! a flow simulation. The air that the shape traps is `air`.
//! Provenance: the terminal speed of a small sphere, g d^2 rho / (18 mu) with a surface that does
//! not move and g d^2 rho / (12 mu) for a gas bubble with a free surface, from the drags 6 pi mu R u
//! (D. Duque, Notes on Fluid Mechanics, "Creeping flow past a sphere") and 4 pi mu R u (MFC
//! equations reference, section 6.2, row "Drag"); the mean speed of a liquid that runs down between
//! two upright plates, g w^2 rho / (12 mu) (Duque, "Poiseuille flow", "Planar flow"); Boyle's law.
//! Standard gravity: NIST, CODATA value "standard acceleration of gravity" (exact).
//! Links and assumptions: docs/decisions/961-bubble-estimate.md.

use crate::air::pressed;
use serde::Serialize;

const GRAVITY: f64 = 9.80665;
/// 18 and 12 of the two speeds, see above. A gap has the 12 too.
const STILL_SURFACE: f64 = 18.0;
const FREE_SURFACE: f64 = 12.0;
/// The formulas hold for slow flow only, well under a Reynolds number of 1 (our own cut).
const MOST_REYNOLDS: f64 = 1.0;
const PA_S_PER_CP: f64 = 1e-3;
const KG_M3_PER_G_CM3: f64 = 1000.0;
const S_PER_MIN: f64 = 60.0;
const MM_PER_M: f64 = 1000.0;

/// A mixed liquid. Every value is above 0.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Liquid {
    pub viscosity_cp: f64,
    pub pot_life_min: f64,
    pub density_g_cm3: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Estimate {
    /// A bubble under this diameter does not get up from the bottom in the pot life, however clean
    /// its surface is, mm.
    pub stays_under_mm: f64,
    /// A bubble over this diameter gets out from the bottom if the liquid stays as thin as when
    /// mixed, mm.
    pub leaves_over_mm: f64,
    /// An upright gap that starts at the surface of the liquid and goes down the whole depth is not
    /// run through in the pot life when it is narrower than this, mm. Only the liquid in the gap
    /// pushes here: with liquid standing over the gap, a narrower one can fill.
    pub gap_mm: f64,
}

/// What rises through `depth_mm` of the liquid in its pot life. None when the bubble would rise
/// too fast for the formulas.
pub fn estimate(liquid: &Liquid, depth_mm: f64) -> Option<Estimate> {
    let mu = liquid.viscosity_cp * PA_S_PER_CP;
    let rho = liquid.density_g_cm3 * KG_M3_PER_G_CM3;
    let speed = depth_mm / MM_PER_M / (liquid.pot_life_min * S_PER_MIN);
    // speed = g d^2 rho / (factor mu), solved for d.
    let size = |factor: f64| (factor * mu * speed / (rho * GRAVITY)).sqrt();
    let (still, free) = (size(STILL_SURFACE), size(FREE_SURFACE));
    let reynolds = rho * speed * still / mu;
    // Not `>`: a value that is no number is refused too.
    (reynolds <= MOST_REYNOLDS).then_some(Estimate {
        stays_under_mm: free * MM_PER_M,
        leaves_over_mm: still * MM_PER_M,
        gap_mm: free * MM_PER_M,
    })
}

/// The diameter in open air of a bubble that has `mm` at `bar` above the atmosphere.
pub fn in_open_air(mm: f64, bar: f64) -> f64 {
    mm / pressed(1.0, bar).cbrt()
}
