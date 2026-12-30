use aerolib_core::isentropic;
use pyo3::exceptions::{PyOverflowError, PyValueError};
use pyo3::prelude::*;

/// Total-to-static pressure ratio for isentropic perfect-gas flow.
/// Gamma defaults to 1.4 when omitted or None.
#[pyfunction]
#[pyo3(signature = (mach, gamma=None))]
fn pressure_ratio(mach: f64, gamma: Option<f64>) -> PyResult<f64> {
    let gamma = gamma.unwrap_or(isentropic::DEFAULT_GAMMA);
    isentropic::pressure_ratio(mach, gamma).map_err(|err| match err {
        isentropic::PressureRatioError::NonFiniteResult => {
            PyOverflowError::new_err(err.to_string())
        }
        _ => PyValueError::new_err(err.to_string()),
    })
}

#[pymodule]
fn aerolib(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(pressure_ratio, m)?)?;
    Ok(())
}
