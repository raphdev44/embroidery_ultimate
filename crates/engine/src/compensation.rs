//! Compensation traction / poussée.
//!
//! Table indicative (spec technique §4), sans interpolation :
//!
//! | Largeur de colonne satin | Compensation |
//! |---|---|
//! | <= 2 mm | +0,15 mm |
//! | 2 -> 6 mm | +0,275 mm |
//! | > 6 mm | +0,40 mm |

pub const PULL_COMP_FINE_MM: f64 = 0.15;
pub const PULL_COMP_MEDIUM_MM: f64 = 0.275;
pub const PULL_COMP_HEAVY_MM: f64 = 0.40;

/// Compensation traction (mm) pour une largeur de colonne satin.
pub fn pull_compensation_for_width(width_mm: f64) -> f64 {
    if width_mm <= 2.0 {
        PULL_COMP_FINE_MM
    } else if width_mm <= 6.0 {
        PULL_COMP_MEDIUM_MM
    } else {
        PULL_COMP_HEAVY_MM
    }
}
