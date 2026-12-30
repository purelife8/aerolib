//! Calorically perfect gas, isentropic flow.

use std::fmt;

/// Default specific heat ratio for the calorically perfect air model.
pub const DEFAULT_GAMMA: f64 = 1.4;

/// The input is outside the model domain, or the result overflows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressureRatioError {
    InvalidMach,
    InvalidGamma,
    NonFiniteResult,
}

impl fmt::Display for PressureRatioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidMach => "Mach number must be finite and non-negative",
            Self::InvalidGamma => "gamma must be finite and greater than 1",
            Self::NonFiniteResult => "pressure ratio is not finite",
        })
    }
}

impl std::error::Error for PressureRatioError {}

/// Returns the dimensionless total-to-static pressure ratio p0/p.
///
/// Assumes a calorically perfect gas and isentropic deceleration.
/// Mach must be finite and non-negative; gamma must be finite and > 1.
pub fn pressure_ratio(mach: f64, gamma: f64) -> Result<f64, PressureRatioError> {
    if !mach.is_finite() || mach < 0.0 {
        return Err(PressureRatioError::InvalidMach);
    }
    if !gamma.is_finite() || gamma <= 1.0 {
        return Err(PressureRatioError::InvalidGamma);
    }

    // log1p preserves accuracy for small Mach and gamma close to 1.
    // Multiply left-to-right to avoid squaring Mach before scaling.
    let scaled_mach_sq = ((gamma - 1.0) * 0.5 * mach) * mach;
    let result = (gamma / (gamma - 1.0) * scaled_mach_sq.ln_1p()).exp();
    if result.is_finite() {
        Ok(result)
    } else {
        Err(PressureRatioError::NonFiniteResult)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_rest() {
        assert_eq!(pressure_ratio(0.0, 1.4), Ok(1.0));
    }

    #[test]
    fn subsonic_reference() {
        let actual = pressure_ratio(0.8, 1.4).unwrap();
        assert!((actual - 1.524_340_009_558_648_6).abs() < 1e-12);
    }

    #[test]
    fn sonic_reference() {
        let actual = pressure_ratio(1.0, 1.4).unwrap();
        assert!((actual - 1.892_929_158_737_854).abs() < 1e-12);
    }

    #[test]
    fn invalid_inputs() {
        for mach in [-1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(
                pressure_ratio(mach, 1.4),
                Err(PressureRatioError::InvalidMach)
            );
        }
        for gamma in [1.0, 0.9, f64::NAN, f64::INFINITY] {
            assert_eq!(
                pressure_ratio(0.8, gamma),
                Err(PressureRatioError::InvalidGamma)
            );
        }
        assert_eq!(
            pressure_ratio(f64::MAX, 1.4),
            Err(PressureRatioError::NonFiniteResult)
        );
    }
}
