//! Native Excel XLL adapter (64-bit Windows).
#![cfg(all(windows, target_arch = "x86_64"))]

use aerolib_core::isentropic;
use xll_rs::types::{XLLError, XllError};
use xllgen::{xll_auto_open, xll_bindgen};

#[xll_bindgen(
    name = "AEROLIB.PRESSURE_RATIO",
    category = "Aerolib",
    args = "mach, gamma",
    help = "Total-to-static pressure ratio for isentropic perfect-gas flow; gamma defaults to 1.4"
)]
pub fn pressure_ratio(mach: f64, gamma: Option<f64>) -> Result<f64, XllError> {
    isentropic::pressure_ratio(mach, gamma.unwrap_or(isentropic::DEFAULT_GAMMA))
        .map_err(|_| XllError::new(XLLError::NUM))
}

xll_auto_open!(strict);

#[cfg(test)]
mod tests {
    use super::*;
    use xll_rs::types::{XLERR_NUM, XLOPER12, XLTYPE_ERR};

    // Invoke the same generated ABI entry point that Excel calls.
    // Every returned XLOPER12 is released through the XLL's free callback.
    fn call_numeric(gamma: &XLOPER12) -> f64 {
        let mach = XLOPER12::from_f64(0.8);
        let result = xl_pressure_ratio(&mach, gamma);
        assert!(!result.is_null());
        // SAFETY: the generated wrapper returned a live XLOPER12.
        let number = unsafe { (&*result).as_f64() };
        xlAutoFree12(result);
        number.expect("Expected a numeric result")
    }

    #[test]
    fn omitted_gamma_defaults_to_air() {
        let expected = 1.524_340_009_558_648_6;
        assert!((call_numeric(&XLOPER12::missing()) - expected).abs() < 1e-12);
        assert!((call_numeric(&XLOPER12::nil()) - expected).abs() < 1e-12);
        assert!((call_numeric(&XLOPER12::from_f64(1.4)) - expected).abs() < 1e-12);
    }

    #[test]
    fn explicit_gamma_is_preserved() {
        let expected = isentropic::pressure_ratio(0.8, 1.67).unwrap();
        assert!((call_numeric(&XLOPER12::from_f64(1.67)) - expected).abs() < 1e-12);
    }

    #[test]
    fn explicit_invalid_gamma_is_not_defaulted() {
        let mach = XLOPER12::from_f64(0.8);
        for gamma in [0.0, 1.0] {
            let ratio = XLOPER12::from_f64(gamma);
            let result = xl_pressure_ratio(&mach, &ratio);
            assert!(!result.is_null());
            // SAFETY: the wrapper returned a live value; inspect the union
            // only when its type tag indicates an Excel error.
            let error = unsafe {
                if (*result).base_type() == XLTYPE_ERR {
                    Some((*result).val.err)
                } else {
                    None
                }
            };
            xlAutoFree12(result);
            assert_eq!(error, Some(XLERR_NUM));
        }
    }
}
