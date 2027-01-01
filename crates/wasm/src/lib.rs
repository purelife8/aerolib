//! JavaScript/WASM bindings for the shared Rust routines.
use aerolib_core::atmosphere;
use aerolib_core::binding::{Options, Scalar};
use aerolib_core::interpolation::{GridInterpolator, Interpolator1D};
use aerolib_core::AeroError;
use js_sys::{Array, Float64Array, Object, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

fn failure(error: AeroError, index: Option<usize>) -> JsValue {
    let message = match index {
        Some(i) => format!("query {i}: {error}"),
        None => error.to_string(),
    };
    match error {
        AeroError::InvalidArgument(_) => js_sys::TypeError::new(&message).into(),
        AeroError::NonConvergence(_) => js_sys::Error::new(&message).into(),
        _ => js_sys::RangeError::new(&message).into(),
    }
}

fn evaluate(op: Scalar, point: &[f64], options: Options) -> Result<f64, JsValue> {
    op.evaluate(point, options).map_err(|e| failure(e, None))
}

fn batch(op: Scalar, queries: &[f64], options: Options) -> Result<Vec<f64>, JsValue> {
    if queries.len() % op.arity() != 0 {
        return Err(failure(
            AeroError::InvalidArgument("wrong query dimensions"),
            None,
        ));
    }
    queries
        .chunks_exact(op.arity())
        .enumerate()
        .map(|(i, q)| op.evaluate(q, options).map_err(|e| failure(e, Some(i))))
        .collect()
}

fn gas(gamma: Option<f64>) -> Options {
    Options {
        gamma: gamma.unwrap_or(aerolib_core::DEFAULT_GAMMA),
        ..Options::default()
    }
}

fn atmosphere_options(
    unit: Option<String>,
    kind: Option<String>,
    delta_t: Option<f64>,
) -> Result<Options, JsValue> {
    let delta_t = delta_t.unwrap_or(0.0);
    atmosphere::validate_delta_t(delta_t).map_err(|e| failure(e, None))?;
    Ok(Options {
        unit: unit
            .as_deref()
            .unwrap_or("m")
            .parse()
            .map_err(|e| failure(e, None))?,
        altitude_type: kind
            .as_deref()
            .unwrap_or("geopotential")
            .parse()
            .map_err(|e| failure(e, None))?,
        delta_t,
        ..Options::default()
    })
}

#[wasm_bindgen]
pub fn pressure_ratio(mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::PressureRatio, &[mach], gas(gamma))
}

#[wasm_bindgen]
pub fn pressure_ratio_batch(queries: &[f64], gamma: Option<f64>) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::PressureRatio, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn temperature_ratio(mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::TemperatureRatio, &[mach], gas(gamma))
}

#[wasm_bindgen]
pub fn temperature_ratio_batch(queries: &[f64], gamma: Option<f64>) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::TemperatureRatio, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn density_ratio(mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::DensityRatio, &[mach], gas(gamma))
}

#[wasm_bindgen]
pub fn density_ratio_batch(queries: &[f64], gamma: Option<f64>) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::DensityRatio, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn area_ratio(mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::AreaRatio, &[mach], gas(gamma))
}

#[wasm_bindgen]
pub fn area_ratio_batch(queries: &[f64], gamma: Option<f64>) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::AreaRatio, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn dynamic_pressure_ratio(mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::DynamicPressureRatio, &[mach], gas(gamma))
}

#[wasm_bindgen]
pub fn dynamic_pressure_ratio_batch(
    queries: &[f64],
    gamma: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::DynamicPressureRatio, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn mass_flow_parameter(mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::MassFlowParameter, &[mach], gas(gamma))
}

#[wasm_bindgen]
pub fn mass_flow_parameter_batch(queries: &[f64], gamma: Option<f64>) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::MassFlowParameter, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn mach_from_pressure_ratio(ratio: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::MachFromPressureRatio, &[ratio], gas(gamma))
}

#[wasm_bindgen]
pub fn mach_from_pressure_ratio_batch(
    queries: &[f64],
    gamma: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::MachFromPressureRatio, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn mach_from_temperature_ratio(ratio: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::MachFromTemperatureRatio, &[ratio], gas(gamma))
}

#[wasm_bindgen]
pub fn mach_from_temperature_ratio_batch(
    queries: &[f64],
    gamma: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::MachFromTemperatureRatio, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn mach_from_density_ratio(ratio: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::MachFromDensityRatio, &[ratio], gas(gamma))
}

#[wasm_bindgen]
pub fn mach_from_density_ratio_batch(
    queries: &[f64],
    gamma: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::MachFromDensityRatio, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn mach_from_dynamic_pressure_ratio(ratio: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::MachFromDynamicPressureRatio, &[ratio], gas(gamma))
}

#[wasm_bindgen]
pub fn mach_from_dynamic_pressure_ratio_batch(
    queries: &[f64],
    gamma: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::MachFromDynamicPressureRatio, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn critical_pressure_coefficient(mach_inf: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::CriticalPressureCoefficient, &[mach_inf], gas(gamma))
}

#[wasm_bindgen]
pub fn critical_pressure_coefficient_batch(
    queries: &[f64],
    gamma: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::CriticalPressureCoefficient, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn dynamic_pressure(pressure: f64, mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::DynamicPressure, &[pressure, mach], gas(gamma))
}

/// Flat pairs in argument order.
#[wasm_bindgen]
pub fn dynamic_pressure_batch(queries: &[f64], gamma: Option<f64>) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::DynamicPressure, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn total_pressure(pressure: f64, mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::TotalPressure, &[pressure, mach], gas(gamma))
}

/// Flat pairs in argument order.
#[wasm_bindgen]
pub fn total_pressure_batch(queries: &[f64], gamma: Option<f64>) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::TotalPressure, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn static_pressure(total_pressure: f64, mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::StaticPressure, &[total_pressure, mach], gas(gamma))
}

/// Flat pairs in argument order.
#[wasm_bindgen]
pub fn static_pressure_batch(queries: &[f64], gamma: Option<f64>) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::StaticPressure, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn total_temperature(temperature: f64, mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    evaluate(Scalar::TotalTemperature, &[temperature, mach], gas(gamma))
}

/// Flat pairs in argument order.
#[wasm_bindgen]
pub fn total_temperature_batch(queries: &[f64], gamma: Option<f64>) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::TotalTemperature, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn static_temperature(
    total_temperature: f64,
    mach: f64,
    gamma: Option<f64>,
) -> Result<f64, JsValue> {
    evaluate(
        Scalar::StaticTemperature,
        &[total_temperature, mach],
        gas(gamma),
    )
}

/// Flat pairs in argument order.
#[wasm_bindgen]
pub fn static_temperature_batch(queries: &[f64], gamma: Option<f64>) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::StaticTemperature, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn pressure_coefficient(
    mach_inf: f64,
    mach_local: f64,
    gamma: Option<f64>,
) -> Result<f64, JsValue> {
    evaluate(
        Scalar::PressureCoefficient,
        &[mach_inf, mach_local],
        gas(gamma),
    )
}

/// Flat pairs in argument order.
#[wasm_bindgen]
pub fn pressure_coefficient_batch(
    queries: &[f64],
    gamma: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(Scalar::PressureCoefficient, queries, gas(gamma))
}

#[wasm_bindgen]
pub fn mach_from_area_ratio(ratio: f64, branch: &str, gamma: Option<f64>) -> Result<f64, JsValue> {
    let mut options = gas(gamma);
    options.branch = Some(branch.parse().map_err(|e| failure(e, None))?);
    evaluate(Scalar::MachFromAreaRatio, &[ratio], options)
}

#[wasm_bindgen]
pub fn mach_from_area_ratio_batch(
    queries: &[f64],
    branch: &str,
    gamma: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    let mut options = gas(gamma);
    options.branch = Some(branch.parse().map_err(|e| failure(e, None))?);
    batch(Scalar::MachFromAreaRatio, queries, options)
}

#[wasm_bindgen]
pub fn speed_of_sound(
    temperature: f64,
    gamma: Option<f64>,
    gas_constant: Option<f64>,
) -> Result<f64, JsValue> {
    let mut options = gas(gamma);
    options.gas_constant = gas_constant.unwrap_or(aerolib_core::AIR_GAS_CONSTANT);
    evaluate(Scalar::SpeedOfSound, &[temperature], options)
}

#[wasm_bindgen]
pub fn speed_of_sound_batch(
    queries: &[f64],
    gamma: Option<f64>,
    gas_constant: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    let mut options = gas(gamma);
    options.gas_constant = gas_constant.unwrap_or(aerolib_core::AIR_GAS_CONSTANT);
    batch(Scalar::SpeedOfSound, queries, options)
}

#[wasm_bindgen]
pub fn isa_temperature(
    altitude: f64,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<f64, JsValue> {
    evaluate(
        Scalar::IsaTemperature,
        &[altitude],
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_temperature_batch(
    queries: &[f64],
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::IsaTemperature,
        queries,
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_pressure(
    altitude: f64,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<f64, JsValue> {
    evaluate(
        Scalar::IsaPressure,
        &[altitude],
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_pressure_batch(
    queries: &[f64],
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::IsaPressure,
        queries,
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_density(
    altitude: f64,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<f64, JsValue> {
    evaluate(
        Scalar::IsaDensity,
        &[altitude],
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_density_batch(
    queries: &[f64],
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::IsaDensity,
        queries,
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_speed_of_sound(
    altitude: f64,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<f64, JsValue> {
    evaluate(
        Scalar::IsaSpeedOfSound,
        &[altitude],
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_speed_of_sound_batch(
    queries: &[f64],
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::IsaSpeedOfSound,
        queries,
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_dynamic_viscosity(
    altitude: f64,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<f64, JsValue> {
    evaluate(
        Scalar::IsaDynamicViscosity,
        &[altitude],
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_dynamic_viscosity_batch(
    queries: &[f64],
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::IsaDynamicViscosity,
        queries,
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_kinematic_viscosity(
    altitude: f64,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<f64, JsValue> {
    evaluate(
        Scalar::IsaKinematicViscosity,
        &[altitude],
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_kinematic_viscosity_batch(
    queries: &[f64],
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::IsaKinematicViscosity,
        queries,
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_thermal_conductivity(
    altitude: f64,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<f64, JsValue> {
    evaluate(
        Scalar::IsaThermalConductivity,
        &[altitude],
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_thermal_conductivity_batch(
    queries: &[f64],
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::IsaThermalConductivity,
        queries,
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_sonic_unit_reynolds_number(
    altitude: f64,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<f64, JsValue> {
    evaluate(
        Scalar::IsaSonicUnitReynoldsNumber,
        &[altitude],
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_sonic_unit_reynolds_number_batch(
    queries: &[f64],
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::IsaSonicUnitReynoldsNumber,
        queries,
        atmosphere_options(unit, altitude_type, delta_t)?,
    )
}

#[wasm_bindgen]
pub fn isa_pressure_altitude(pressure: f64, unit: Option<String>) -> Result<f64, JsValue> {
    evaluate(
        Scalar::IsaPressureAltitude,
        &[pressure],
        atmosphere_options(unit, None, None)?,
    )
}

#[wasm_bindgen]
pub fn isa_pressure_altitude_batch(
    queries: &[f64],
    unit: Option<String>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::IsaPressureAltitude,
        queries,
        atmosphere_options(unit, None, None)?,
    )
}

#[wasm_bindgen]
pub fn geometric_to_geopotential(altitude: f64, unit: Option<String>) -> Result<f64, JsValue> {
    evaluate(
        Scalar::GeometricToGeopotential,
        &[altitude],
        atmosphere_options(unit, None, None)?,
    )
}

#[wasm_bindgen]
pub fn geometric_to_geopotential_batch(
    queries: &[f64],
    unit: Option<String>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::GeometricToGeopotential,
        queries,
        atmosphere_options(unit, None, None)?,
    )
}

#[wasm_bindgen]
pub fn geopotential_to_geometric(altitude: f64, unit: Option<String>) -> Result<f64, JsValue> {
    evaluate(
        Scalar::GeopotentialToGeometric,
        &[altitude],
        atmosphere_options(unit, None, None)?,
    )
}

#[wasm_bindgen]
pub fn geopotential_to_geometric_batch(
    queries: &[f64],
    unit: Option<String>,
) -> Result<Vec<f64>, JsValue> {
    batch(
        Scalar::GeopotentialToGeometric,
        queries,
        atmosphere_options(unit, None, None)?,
    )
}

#[wasm_bindgen]
pub fn isa_reynolds_number(
    altitude: f64,
    mach: f64,
    length: Option<f64>,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<f64, JsValue> {
    let mut options = atmosphere_options(unit, altitude_type, delta_t)?;
    options.length = length.unwrap_or(1.0);
    evaluate(Scalar::IsaReynoldsNumber, &[altitude, mach], options)
}

#[wasm_bindgen]
pub fn isa_reynolds_number_batch(
    queries: &[f64],
    length: Option<f64>,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    let mut options = atmosphere_options(unit, altitude_type, delta_t)?;
    options.length = length.unwrap_or(1.0);
    batch(Scalar::IsaReynoldsNumber, queries, options)
}

const FIELDS: [&str; 8] = [
    "temperature",
    "pressure",
    "density",
    "speed_of_sound",
    "dynamic_viscosity",
    "kinematic_viscosity",
    "thermal_conductivity",
    "sonic_unit_reynolds_number",
];

#[wasm_bindgen]
pub fn isa(
    altitude: f64,
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<JsValue, JsValue> {
    let o = atmosphere_options(unit, altitude_type, delta_t)?;
    let state =
        atmosphere::isa_with_delta_t(o.unit.to_metres(altitude), o.altitude_type, o.delta_t)
            .map_err(|e| failure(e, None))?;
    let object = Object::new();
    for (key, value) in FIELDS.into_iter().zip(state.as_array()) {
        Reflect::set(&object, &JsValue::from_str(key), &JsValue::from_f64(value))?;
    }
    Ok(object.into())
}

/// Flat N x 8 array, same order as the ISA object.
#[wasm_bindgen]
pub fn isa_batch(
    altitudes: &[f64],
    unit: Option<String>,
    altitude_type: Option<String>,
    delta_t: Option<f64>,
) -> Result<Vec<f64>, JsValue> {
    let o = atmosphere_options(unit, altitude_type, delta_t)?;
    let mut result = Vec::new();
    for (i, &altitude) in altitudes.iter().enumerate() {
        let state =
            atmosphere::isa_with_delta_t(o.unit.to_metres(altitude), o.altitude_type, o.delta_t)
                .map_err(|e| failure(e, Some(i)))?;
        result.extend_from_slice(&state.as_array());
    }
    Ok(result)
}

fn interpolator(
    x: &[f64],
    y: &[f64],
    method: Option<String>,
    extrapolation: Option<String>,
) -> Result<Interpolator1D, JsValue> {
    let method = method
        .as_deref()
        .unwrap_or("linear")
        .parse()
        .map_err(|e| failure(e, None))?;
    let extrapolation = extrapolation
        .as_deref()
        .unwrap_or("error")
        .parse()
        .map_err(|e| failure(e, None))?;
    Interpolator1D::new(x, y, method, extrapolation).map_err(|e| failure(e, None))
}

#[wasm_bindgen]
pub fn interp1d(
    x_query: f64,
    x_data: &[f64],
    y_data: &[f64],
    method: Option<String>,
    extrapolation: Option<String>,
) -> Result<f64, JsValue> {
    interpolator(x_data, y_data, method, extrapolation)?
        .evaluate(x_query)
        .map_err(|e| failure(e, None))
}

#[wasm_bindgen]
pub fn interp1d_batch(
    queries: &[f64],
    x_data: &[f64],
    y_data: &[f64],
    method: Option<String>,
    extrapolation: Option<String>,
) -> Result<Vec<f64>, JsValue> {
    let interpolator = interpolator(x_data, y_data, method, extrapolation)?;
    queries
        .iter()
        .enumerate()
        .map(|(i, &q)| interpolator.evaluate(q).map_err(|e| failure(e, Some(i))))
        .collect()
}

fn grid(
    axes: &[&[f64]],
    values: &[f64],
    extrapolation: Option<String>,
) -> Result<GridInterpolator, JsValue> {
    let extrapolation = extrapolation
        .as_deref()
        .unwrap_or("error")
        .parse()
        .map_err(|e| failure(e, None))?;
    GridInterpolator::new(axes, values, extrapolation).map_err(|e| failure(e, None))
}

fn grid_batch(
    points: &[f64],
    axes: &[&[f64]],
    values: &[f64],
    extrapolation: Option<String>,
) -> Result<Vec<f64>, JsValue> {
    let grid = grid(axes, values, extrapolation)?;
    if points.len() % axes.len() != 0 {
        return Err(failure(
            AeroError::InvalidArgument("wrong point dimensions"),
            None,
        ));
    }
    points
        .chunks_exact(axes.len())
        .enumerate()
        .map(|(i, q)| grid.evaluate(q).map_err(|e| failure(e, Some(i))))
        .collect()
}

#[wasm_bindgen]
pub fn interp2d(
    x: f64,
    y: f64,
    x_data: &[f64],
    y_data: &[f64],
    values: &[f64],
    extrapolation: Option<String>,
) -> Result<f64, JsValue> {
    grid(&[x_data, y_data], values, extrapolation)?
        .evaluate(&[x, y])
        .map_err(|e| failure(e, None))
}

#[wasm_bindgen]
pub fn interp2d_batch(
    points: &[f64],
    x_data: &[f64],
    y_data: &[f64],
    values: &[f64],
    extrapolation: Option<String>,
) -> Result<Vec<f64>, JsValue> {
    grid_batch(points, &[x_data, y_data], values, extrapolation)
}

#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn interp3d(
    x: f64,
    y: f64,
    z: f64,
    x_data: &[f64],
    y_data: &[f64],
    z_data: &[f64],
    values: &[f64],
    extrapolation: Option<String>,
) -> Result<f64, JsValue> {
    grid(&[x_data, y_data, z_data], values, extrapolation)?
        .evaluate(&[x, y, z])
        .map_err(|e| failure(e, None))
}

#[wasm_bindgen]
pub fn interp3d_batch(
    points: &[f64],
    x_data: &[f64],
    y_data: &[f64],
    z_data: &[f64],
    values: &[f64],
    extrapolation: Option<String>,
) -> Result<Vec<f64>, JsValue> {
    grid_batch(points, &[x_data, y_data, z_data], values, extrapolation)
}

fn read_axes(axes: &Array) -> Result<Vec<Vec<f64>>, JsValue> {
    if axes.length() == 0 || axes.length() > 16 {
        return Err(failure(
            AeroError::InvalidData("grid must have 1 to 16 axes"),
            None,
        ));
    }
    axes.iter()
        .map(|axis| {
            if let Some(array) = axis.dyn_ref::<Float64Array>() {
                Ok(array.to_vec())
            } else if let Some(array) = axis.dyn_ref::<Array>() {
                array
                    .iter()
                    .map(|v| {
                        v.as_f64().ok_or_else(|| {
                            failure(AeroError::InvalidData("axis must be numeric"), None)
                        })
                    })
                    .collect()
            } else {
                Err(failure(
                    AeroError::InvalidData("axis must be an array"),
                    None,
                ))
            }
        })
        .collect()
}

#[wasm_bindgen]
pub fn interpn(
    point: &[f64],
    axes: &Array,
    values: &[f64],
    extrapolation: Option<String>,
) -> Result<f64, JsValue> {
    let axes = read_axes(axes)?;
    let axes: Vec<_> = axes.iter().map(Vec::as_slice).collect();
    grid(&axes, values, extrapolation)?
        .evaluate(point)
        .map_err(|e| failure(e, None))
}

#[wasm_bindgen]
pub fn interpn_batch(
    points: &[f64],
    axes: &Array,
    values: &[f64],
    extrapolation: Option<String>,
) -> Result<Vec<f64>, JsValue> {
    let axes = read_axes(axes)?;
    let axes: Vec<_> = axes.iter().map(Vec::as_slice).collect();
    grid_batch(points, &axes, values, extrapolation)
}
