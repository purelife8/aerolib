//! Private native batch interface; the Python facade handles NumPy shapes.
use aerolib_core::atmosphere;
use aerolib_core::binding::{Options, Scalar};
use aerolib_core::interpolation::{GridInterpolator, Interpolator1D};
use aerolib_core::AeroError;
use pyo3::exceptions::{PyOverflowError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;

fn py_error(error: AeroError, index: Option<usize>) -> PyErr {
    let message = match index {
        Some(i) => format!("query {i}: {error}"),
        None => error.to_string(),
    };
    match error {
        AeroError::NumericalError(_) => PyOverflowError::new_err(message),
        AeroError::NonConvergence(_) => PyRuntimeError::new_err(message),
        _ => PyValueError::new_err(message),
    }
}

#[pyfunction]
#[pyo3(signature = (name, queries, gamma=None, gas_constant=None, branch=None, unit="m", altitude_type="geopotential", length=1.0, delta_t=0.0))]
#[allow(clippy::too_many_arguments)]
fn scalar_batch(
    name: &str,
    queries: Vec<f64>,
    gamma: Option<f64>,
    gas_constant: Option<f64>,
    branch: Option<&str>,
    unit: &str,
    altitude_type: &str,
    length: f64,
    delta_t: f64,
) -> PyResult<Vec<f64>> {
    atmosphere::validate_delta_t(delta_t).map_err(|e| py_error(e, None))?;
    let op: Scalar = name.parse().map_err(|e| py_error(e, None))?;
    let defaults = Options::default();
    let options = Options {
        gamma: gamma.unwrap_or(defaults.gamma),
        gas_constant: gas_constant.unwrap_or(defaults.gas_constant),
        branch: branch
            .map(str::parse)
            .transpose()
            .map_err(|e| py_error(e, None))?,
        unit: unit.parse().map_err(|e| py_error(e, None))?,
        altitude_type: altitude_type.parse().map_err(|e| py_error(e, None))?,
        length,
        delta_t,
    };
    if queries.len() % op.arity() != 0 {
        return Err(PyValueError::new_err("invalid query dimensions"));
    }
    queries
        .chunks_exact(op.arity())
        .enumerate()
        .map(|(i, q)| op.evaluate(q, options).map_err(|e| py_error(e, Some(i))))
        .collect()
}

#[pyfunction]
#[pyo3(signature = (altitudes, unit, altitude_type, delta_t=0.0))]
fn isa_batch(
    altitudes: Vec<f64>,
    unit: &str,
    altitude_type: &str,
    delta_t: f64,
) -> PyResult<Vec<f64>> {
    atmosphere::validate_delta_t(delta_t).map_err(|e| py_error(e, None))?;
    let unit: atmosphere::AltitudeUnit = unit.parse().map_err(|e| py_error(e, None))?;
    let kind = altitude_type.parse().map_err(|e| py_error(e, None))?;
    let mut values = Vec::new();
    for (i, h) in altitudes.into_iter().enumerate() {
        let state = atmosphere::isa_with_delta_t(unit.to_metres(h), kind, delta_t)
            .map_err(|e| py_error(e, Some(i)))?;
        values.extend_from_slice(&state.as_array());
    }
    Ok(values)
}

#[pyclass(name = "_Interpolator1D")]
struct PyInterpolator {
    inner: Interpolator1D,
}

#[pymethods]
impl PyInterpolator {
    #[new]
    fn new(x: Vec<f64>, y: Vec<f64>, method: &str, extrapolation: &str) -> PyResult<Self> {
        let method = method.parse().map_err(|e| py_error(e, None))?;
        let extrapolation = extrapolation.parse().map_err(|e| py_error(e, None))?;
        Ok(Self {
            inner: Interpolator1D::new(&x, &y, method, extrapolation)
                .map_err(|e| py_error(e, None))?,
        })
    }

    fn evaluate(&self, queries: Vec<f64>) -> PyResult<Vec<f64>> {
        queries
            .into_iter()
            .enumerate()
            .map(|(i, q)| self.inner.evaluate(q).map_err(|e| py_error(e, Some(i))))
            .collect()
    }
}

#[pyfunction]
fn grid_batch(
    points: Vec<f64>,
    axes: Vec<Vec<f64>>,
    values: Vec<f64>,
    extrapolation: &str,
) -> PyResult<Vec<f64>> {
    let axes: Vec<_> = axes.iter().map(Vec::as_slice).collect();
    let extrapolation = extrapolation.parse().map_err(|e| py_error(e, None))?;
    let grid =
        GridInterpolator::new(&axes, &values, extrapolation).map_err(|e| py_error(e, None))?;
    if points.len() % axes.len() != 0 {
        return Err(PyValueError::new_err("invalid query dimensions"));
    }
    points
        .chunks_exact(axes.len())
        .enumerate()
        .map(|(i, q)| grid.evaluate(q).map_err(|e| py_error(e, Some(i))))
        .collect()
}

#[pymodule]
fn _aerolib(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(scalar_batch, m)?)?;
    m.add_function(wrap_pyfunction!(isa_batch, m)?)?;
    m.add_function(wrap_pyfunction!(grid_batch, m)?)?;
    m.add_class::<PyInterpolator>()?;
    Ok(())
}
