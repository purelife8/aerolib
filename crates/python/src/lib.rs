use aerolib_core::isentropic;
use pyo3::exceptions::{PyOverflowError, PyValueError};
use pyo3::prelude::*;

/// Total-to-static pressure ratio for isentropic perfect-gas flow.
#[pyfunction]
fn pressure_ratio(mach: f64, gamma: f64) -> PyResult<f64> {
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
