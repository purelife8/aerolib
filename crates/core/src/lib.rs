//! Platform-independent aerodynamic calculations.

pub mod atmosphere;
pub mod binding;
pub mod interpolation;
pub mod isentropic;

use std::fmt;

/// Default specific heat ratio of calorically perfect air.
pub const DEFAULT_GAMMA: f64 = 1.4;
/// Specific gas constant of dry air, J/(kg K).
pub const AIR_GAS_CONSTANT: f64 = 287.05287;

/// Shared calculation errors, independent of the target language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AeroError {
    InvalidArgument(&'static str),
    InvalidData(&'static str),
    DomainError(&'static str),
    NumericalError(&'static str),
    OutOfRange(&'static str),
    NonConvergence(&'static str),
}

impl fmt::Display for AeroError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidArgument(message)
            | Self::InvalidData(message)
            | Self::DomainError(message)
            | Self::NumericalError(message)
            | Self::OutOfRange(message)
            | Self::NonConvergence(message) => message,
        };
        f.write_str(message)
    }
}

impl std::error::Error for AeroError {}

pub type Result<T> = std::result::Result<T, AeroError>;

pub(crate) fn finite(value: f64) -> Result<f64> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(AeroError::NumericalError("result is not finite"))
    }
}

pub(crate) fn positive(value: f64, message: &'static str) -> Result<()> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(AeroError::DomainError(message))
    }
}
