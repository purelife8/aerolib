//! Native Excel XLL adapter (64-bit Windows).
#![cfg(all(windows, target_arch = "x86_64"))]

use aerolib_core::isentropic;
use xll_rs::types::{XLLError, XllError};
use xllgen::{xll_auto_open, xll_bindgen};

#[xll_bindgen(
    name = "AEROLIB.PRESSURE_RATIO",
    category = "Aerolib",
    args = "mach, gamma",
    help = "Total-to-static pressure ratio for isentropic perfect-gas flow"
)]
pub fn pressure_ratio(mach: f64, gamma: f64) -> Result<f64, XllError> {
    isentropic::pressure_ratio(mach, gamma).map_err(|_| XllError::new(XLLError::NUM))
}

xll_auto_open!(strict);
