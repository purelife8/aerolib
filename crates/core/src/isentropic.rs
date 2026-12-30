//! Calorically perfect gas, isentropic flow.

use std::fmt;

/// Default specific heat ratio for the calorically perfect air model.
pub use crate::DEFAULT_GAMMA;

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

// The original pressure_ratio signature is retained for source compatibility.
use crate::{finite, positive, AeroError, Result as AeroResult};

impl From<PressureRatioError> for AeroError {
    fn from(error: PressureRatioError) -> Self {
        match error {
            PressureRatioError::InvalidMach => {
                Self::DomainError("Mach must be finite and non-negative")
            }
            PressureRatioError::InvalidGamma => Self::DomainError("gamma must be finite and > 1"),
            PressureRatioError::NonFiniteResult => {
                Self::NumericalError("pressure ratio is not finite")
            }
        }
    }
}

fn check_gamma(gamma: f64) -> AeroResult<()> {
    if gamma.is_finite() && gamma > 1.0 {
        Ok(())
    } else {
        Err(AeroError::DomainError("gamma must be finite and > 1"))
    }
}

fn check_mach(mach: f64) -> AeroResult<()> {
    if mach.is_finite() && mach >= 0.0 {
        Ok(())
    } else {
        Err(AeroError::DomainError(
            "Mach must be finite and non-negative",
        ))
    }
}

fn log_f(mach: f64, gamma: f64) -> AeroResult<f64> {
    check_mach(mach)?;
    check_gamma(gamma)?;
    let scaled = ((gamma - 1.0) * 0.5 * mach) * mach;
    finite(scaled.ln_1p())
}

pub fn temperature_ratio(mach: f64, gamma: f64) -> AeroResult<f64> {
    finite(log_f(mach, gamma)?.exp())
}

pub fn density_ratio(mach: f64, gamma: f64) -> AeroResult<f64> {
    finite((log_f(mach, gamma)? / (gamma - 1.0)).exp())
}

/// Dynamic-to-static pressure ratio, q/p (not impact pressure).
pub fn dynamic_pressure_ratio(mach: f64, gamma: f64) -> AeroResult<f64> {
    check_mach(mach)?;
    check_gamma(gamma)?;
    finite(((gamma * 0.5) * mach) * mach)
}

fn log_area(log_m: f64, gamma: f64) -> f64 {
    let m = log_m.exp();
    let d = gamma - 1.0;
    // For Mach near unity, use log1p of the difference from the sonic state.
    let z = d / (gamma + 1.0) * ((m - 1.0) * (m + 1.0));
    if z.is_finite() && z > -1.0 {
        (0.5 + 1.0 / d) * z.ln_1p() - log_m
    } else {
        let x = (0.5 * d).ln() + 2.0 * log_m;
        let lf = if x > 0.0 {
            x + (-x).exp().ln_1p()
        } else {
            x.exp().ln_1p()
        };
        (0.5 + 1.0 / d) * (lf - (0.5 * d).ln_1p()) - log_m
    }
}

pub fn area_ratio(mach: f64, gamma: f64) -> AeroResult<f64> {
    positive(mach, "Mach must be finite and positive for area ratio")?;
    check_gamma(gamma)?;
    Ok(finite(log_area(mach.ln(), gamma).exp())?.max(1.0))
}

/// Dimensionless mass flow, mass_flow * sqrt(R*T0)/(area*p0).
pub fn mass_flow_parameter(mach: f64, gamma: f64) -> AeroResult<f64> {
    let lf = log_f(mach, gamma)?;
    if mach == 0.0 {
        return Ok(0.0);
    }
    finite((0.5 * gamma.ln() + mach.ln() - (0.5 + 1.0 / (gamma - 1.0)) * lf).exp())
}

pub fn speed_of_sound(temperature: f64, gamma: f64, gas_constant: f64) -> AeroResult<f64> {
    positive(temperature, "temperature must be finite and positive")?;
    positive(gas_constant, "gas constant must be finite and positive")?;
    check_gamma(gamma)?;
    finite(gamma.sqrt() * gas_constant.sqrt() * temperature.sqrt())
}

pub fn dynamic_pressure(pressure: f64, mach: f64, gamma: f64) -> AeroResult<f64> {
    positive(pressure, "pressure must be finite and positive")?;
    finite(pressure * dynamic_pressure_ratio(mach, gamma)?)
}

pub fn total_pressure(pressure: f64, mach: f64, gamma: f64) -> AeroResult<f64> {
    positive(pressure, "pressure must be finite and positive")?;
    finite(pressure * pressure_ratio(mach, gamma)?)
}

pub fn static_pressure(total_pressure: f64, mach: f64, gamma: f64) -> AeroResult<f64> {
    positive(total_pressure, "total pressure must be finite and positive")?;
    finite(total_pressure / pressure_ratio(mach, gamma)?)
}

pub fn total_temperature(temperature: f64, mach: f64, gamma: f64) -> AeroResult<f64> {
    positive(temperature, "temperature must be finite and positive")?;
    finite(temperature * temperature_ratio(mach, gamma)?)
}

pub fn static_temperature(total_temperature: f64, mach: f64, gamma: f64) -> AeroResult<f64> {
    positive(
        total_temperature,
        "total temperature must be finite and positive",
    )?;
    finite(total_temperature / temperature_ratio(mach, gamma)?)
}

fn ratio_log(ratio: f64, gamma: f64) -> AeroResult<f64> {
    check_gamma(gamma)?;
    if !ratio.is_finite() || ratio < 1.0 {
        return Err(AeroError::DomainError("ratio must be finite and >= 1"));
    }
    Ok(ratio.ln())
}

fn mach_from_log_f(log: f64, gamma: f64) -> AeroResult<f64> {
    finite((log.exp_m1() / (0.5 * (gamma - 1.0))).sqrt())
}

pub fn mach_from_pressure_ratio(ratio: f64, gamma: f64) -> AeroResult<f64> {
    mach_from_log_f(ratio_log(ratio, gamma)? * ((gamma - 1.0) / gamma), gamma)
}

pub fn mach_from_density_ratio(ratio: f64, gamma: f64) -> AeroResult<f64> {
    mach_from_log_f(ratio_log(ratio, gamma)? * (gamma - 1.0), gamma)
}

pub fn mach_from_temperature_ratio(ratio: f64, gamma: f64) -> AeroResult<f64> {
    ratio_log(ratio, gamma)?;
    finite(((ratio - 1.0) / (0.5 * (gamma - 1.0))).sqrt())
}

pub fn mach_from_dynamic_pressure_ratio(ratio: f64, gamma: f64) -> AeroResult<f64> {
    check_gamma(gamma)?;
    if !ratio.is_finite() || ratio < 0.0 {
        return Err(AeroError::DomainError(
            "dynamic pressure ratio must be finite and non-negative",
        ));
    }
    finite((ratio / (gamma * 0.5)).sqrt())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MachBranch {
    Subsonic,
    Supersonic,
}

impl std::str::FromStr for MachBranch {
    type Err = AeroError;
    fn from_str(value: &str) -> AeroResult<Self> {
        match value {
            "subsonic" => Ok(Self::Subsonic),
            "supersonic" => Ok(Self::Supersonic),
            _ => Err(AeroError::InvalidArgument("invalid Mach branch")),
        }
    }
}

/// Invert area ratio on the explicitly requested branch in log(M).
pub fn mach_from_area_ratio(ratio: f64, branch: MachBranch, gamma: f64) -> AeroResult<f64> {
    let target = ratio_log(ratio, gamma)?;
    if ratio == 1.0 {
        return Ok(1.0);
    }
    let sign = if branch == MachBranch::Subsonic {
        -1.0
    } else {
        1.0
    };
    let mut lo = 0.0;
    let mut hi = 1.0;
    let max = if sign < 0.0 { 744.0 } else { 709.0 };
    while log_area(sign * hi, gamma) < target && hi < max {
        hi = (hi * 2.0).min(max);
    }
    if log_area(sign * hi, gamma) < target {
        return Err(AeroError::NonConvergence(
            "area ratio has no representable solution",
        ));
    }
    for _ in 0..256 {
        let mid = (lo + hi) * 0.5;
        let value = log_area(sign * mid, gamma);
        if (value - target).abs() <= 1e-13 * target.max(1e-10) || mid == lo || mid == hi {
            let mach = (sign * mid).exp();
            let residual = log_area(mach.ln(), gamma) - target;
            if mach != 1.0 && residual.abs() <= 1e-10 {
                return finite(mach);
            }
            break;
        }
        if value < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Err(AeroError::NonConvergence(
        "area ratio inversion did not converge",
    ))
}

/// Pressure coefficient assuming equal stagnation pressure.
pub fn pressure_coefficient(mach_inf: f64, mach_local: f64, gamma: f64) -> AeroResult<f64> {
    positive(mach_inf, "freestream Mach must be finite and positive")?;
    check_mach(mach_local)?;
    check_gamma(gamma)?;
    if mach_inf == mach_local {
        return Ok(0.0);
    }
    let d = gamma - 1.0;
    let a = log_f(mach_inf, gamma)?;
    let b = log_f(mach_local, gamma)?;
    // log(F_inf/F_local) without subtracting nearly equal logarithms.
    let delta = (0.5 * d * (mach_inf - mach_local)) * (mach_inf + mach_local);
    let relative = delta / b.exp();
    let log_ratio = if relative.is_finite() && relative > -1.0 {
        relative.ln_1p()
    } else {
        a - b
    };
    finite((gamma / d * log_ratio).exp_m1() / dynamic_pressure_ratio(mach_inf, gamma)?)
}

/// Critical pressure coefficient (local Mach = 1).
pub fn critical_pressure_coefficient(mach_inf: f64, gamma: f64) -> AeroResult<f64> {
    pressure_coefficient(mach_inf, 1.0, gamma)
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
