//! Native 64-bit Excel XLL. Type Q arguments let Excel coerce references
//! into values; each result owns its cells until xlAutoFree12 is called.
#![cfg(all(windows, target_arch = "x86_64"))]

use aerolib_core::atmosphere;
use aerolib_core::binding::{Options, Scalar};
use aerolib_core::interpolation::{Extrapolation, GridInterpolator, Interpolator1D};
use aerolib_core::AeroError;
use std::panic::{catch_unwind, AssertUnwindSafe};
use xll_rs::convert::build_multi;
pub use xll_rs::memory::xlAutoFree12;
use xll_rs::register::Reg;
use xll_rs::returning::XlReturn;
use xll_rs::types::*;

type XResult<T> = Result<T, i32>;
type Return = *mut XLOPER12;

fn error_code(error: AeroError) -> i32 {
    match error {
        AeroError::InvalidArgument(_) | AeroError::InvalidData(_) => XLERR_VALUE,
        AeroError::OutOfRange(_) => XLERR_NA,
        _ => XLERR_NUM,
    }
}

fn guarded(f: impl FnOnce() -> XResult<Return>) -> Return {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(value)) => value,
        Ok(Err(code)) => XlReturn::err(code).into_raw(),
        Err(_) => XlReturn::err(XLERR_VALUE).into_raw(),
    }
}

fn result_cell(value: XResult<f64>) -> XLOPER12 {
    match value {
        Ok(number) => XLOPER12::from_f64(number),
        Err(code) => XLOPER12::from_err(code),
    }
}

// Excel limits: ensure that dimensions and allocation products fit before use.
fn size(rows: usize, cols: usize) -> XResult<usize> {
    if rows == 0 || cols == 0 || rows > 1_048_576 || cols > 16_384 {
        return Err(XLERR_VALUE);
    }
    rows.checked_mul(cols).ok_or(XLERR_VALUE)
}

struct Matrix<'a> {
    rows: usize,
    cols: usize,
    cells: &'a [XLOPER12],
}

impl<'a> Matrix<'a> {
    fn read(value: &'a XLOPER12) -> XResult<Self> {
        if value.base_type() == XLTYPE_MULTI {
            // SAFETY: the tag is multi; Excel owns a live contiguous array
            // for the duration of the UDF call.
            let array = unsafe { &*value.val.array };
            let rows = usize::try_from(array.rows).map_err(|_| XLERR_VALUE)?;
            let cols = usize::try_from(array.columns).map_err(|_| XLERR_VALUE)?;
            let n = size(rows, cols)?;
            if array.lparray.is_null() {
                return Err(XLERR_VALUE);
            }
            let cells = unsafe { std::slice::from_raw_parts(array.lparray, n) };
            Ok(Self { rows, cols, cells })
        } else {
            Ok(Self {
                rows: 1,
                cols: 1,
                cells: std::slice::from_ref(value),
            })
        }
    }

    fn at(&self, row: usize, col: usize) -> &XLOPER12 {
        let row = if self.rows == 1 { 0 } else { row };
        let col = if self.cols == 1 { 0 } else { col };
        &self.cells[row * self.cols + col]
    }

    fn numeric(&self) -> XResult<Vec<f64>> {
        self.cells
            .iter()
            .map(|value| {
                let number = value.as_f64().ok_or(XLERR_VALUE)?;
                if number.is_finite() {
                    Ok(number)
                } else {
                    Err(XLERR_VALUE)
                }
            })
            .collect()
    }

    fn vector(&self) -> XResult<Vec<f64>> {
        if self.rows != 1 && self.cols != 1 {
            return Err(XLERR_VALUE);
        }
        self.numeric()
    }
}

fn blank(value: &XLOPER12) -> bool {
    matches!(value.base_type(), XLTYPE_MISSING | XLTYPE_NIL)
}

fn number(value: &XLOPER12) -> XResult<f64> {
    if value.base_type() == XLTYPE_ERR {
        // SAFETY: checked error tag.
        return Err(unsafe { value.val.err });
    }
    let number = value.as_f64().ok_or(XLERR_VALUE)?;
    if number.is_finite() {
        Ok(number)
    } else {
        Err(XLERR_NUM)
    }
}

fn scalar(value: &XLOPER12) -> XResult<&XLOPER12> {
    let matrix = Matrix::read(value)?;
    if matrix.cells.len() != 1 {
        return Err(XLERR_VALUE);
    }
    Ok(&matrix.cells[0])
}

fn optional_num(value: &XLOPER12, default: f64) -> XResult<f64> {
    let value = scalar(value)?;
    if blank(value) {
        Ok(default)
    } else {
        number(value)
    }
}

fn text(value: &XLOPER12, default: Option<&str>) -> XResult<String> {
    let value = scalar(value)?;
    if blank(value) {
        default.map(str::to_owned).ok_or(XLERR_VALUE)
    } else {
        value.as_string().ok_or(XLERR_VALUE)
    }
}

fn gas(gamma: &XLOPER12) -> XResult<Options> {
    let mut options = Options::default();
    options.gamma = optional_num(gamma, options.gamma)?;
    if options.gamma <= 1.0 {
        return Err(XLERR_NUM);
    }
    Ok(options)
}

fn isa_options(unit: &XLOPER12, altitude_type: &XLOPER12, delta_t: &XLOPER12) -> XResult<Options> {
    Ok(Options {
        unit: text(unit, Some("m"))?.parse().map_err(error_code)?,
        altitude_type: text(altitude_type, Some("geopotential"))?
            .parse()
            .map_err(error_code)?,
        delta_t: optional_num(delta_t, 0.0)?,
        ..Options::default()
    })
}

fn extrapolation(value: &XLOPER12) -> XResult<Extrapolation> {
    text(value, Some("error"))?.parse().map_err(error_code)
}

fn output(cells: Vec<XLOPER12>, rows: usize, cols: usize) -> XResult<Return> {
    if size(rows, cols)? != cells.len() {
        return Err(XLERR_VALUE);
    }
    if rows == 1 && cols == 1 {
        let cell = cells.into_iter().next().ok_or(XLERR_VALUE)?;
        Ok(XlReturn::from_oper(cell).into_raw())
    } else {
        // Transfer a length-sized allocation to the xll-rs free callback.
        Ok(build_multi(cells.into_boxed_slice().into_vec(), rows, cols))
    }
}

fn broadcast(inputs: &[Matrix<'_>], f: impl Fn(&[f64]) -> XResult<f64>) -> XResult<Return> {
    let rows = inputs.iter().map(|m| m.rows).max().ok_or(XLERR_VALUE)?;
    let cols = inputs.iter().map(|m| m.cols).max().ok_or(XLERR_VALUE)?;
    if inputs
        .iter()
        .any(|m| (m.rows != rows && m.rows != 1) || (m.cols != cols && m.cols != 1))
    {
        return Err(XLERR_VALUE);
    }
    let mut result = Vec::new();
    result
        .try_reserve_exact(size(rows, cols)?)
        .map_err(|_| XLERR_NUM)?;
    let mut query = Vec::with_capacity(inputs.len());
    for row in 0..rows {
        for col in 0..cols {
            query.clear();
            let evaluated = (|| {
                for input in inputs {
                    query.push(number(input.at(row, col))?);
                }
                f(&query)
            })();
            result.push(result_cell(evaluated));
        }
    }
    output(result, rows, cols)
}

fn scalar_query(op: Scalar, args: &[&XLOPER12], options: Options) -> XResult<Return> {
    let matrices: Vec<_> = args
        .iter()
        .map(|v| Matrix::read(v))
        .collect::<XResult<_>>()?;
    broadcast(&matrices, |q| op.evaluate(q, options).map_err(error_code))
}

fn grid_query(grid: &GridInterpolator, args: &[&XLOPER12]) -> XResult<Return> {
    let matrices: Vec<_> = args
        .iter()
        .map(|v| Matrix::read(v))
        .collect::<XResult<_>>()?;
    broadcast(&matrices, |q| grid.evaluate(q).map_err(error_code))
}

// One entry point per worksheet function, with a panic barrier.
macro_rules! udf {
    ($symbol:ident, ($($arg:ident),+), $body:expr) => {
        #[no_mangle]
        pub extern "system" fn $symbol($($arg: *const XLOPER12),+) -> Return {
            guarded(|| {
                // SAFETY: Excel passes live XLOPER12 arguments according to
                // the registered Q ABI. A null pointer is rejected.
                $(let $arg = unsafe { $arg.as_ref() }.ok_or(XLERR_VALUE)?;)+
                $body
            })
        }
    }
}

macro_rules! gas_unary {
    ($symbol:ident, $op:ident) => {
        udf!(
            $symbol,
            (q, gamma),
            scalar_query(Scalar::$op, &[q], gas(gamma)?)
        );
    };
}
macro_rules! gas_binary {
    ($symbol:ident, $op:ident) => {
        udf!(
            $symbol,
            (q, r, gamma),
            scalar_query(Scalar::$op, &[q, r], gas(gamma)?)
        );
    };
}
macro_rules! isa_unary {
    ($symbol:ident, $op:ident) => {
        udf!(
            $symbol,
            (q, unit, kind, delta_t),
            scalar_query(Scalar::$op, &[q], isa_options(unit, kind, delta_t)?)
        );
    };
}
macro_rules! unit_unary {
    ($symbol:ident, $op:ident) => {
        udf!(
            $symbol,
            (q, unit),
            scalar_query(
                Scalar::$op,
                &[q],
                isa_options(unit, &XLOPER12::missing(), &XLOPER12::missing())?
            )
        );
    };
}

gas_unary!(xl_pressure_ratio, PressureRatio);
gas_unary!(xl_temperature_ratio, TemperatureRatio);
gas_unary!(xl_density_ratio, DensityRatio);
gas_unary!(xl_area_ratio, AreaRatio);
gas_unary!(xl_dynamic_pressure_ratio, DynamicPressureRatio);
gas_unary!(xl_mass_flow_parameter, MassFlowParameter);
gas_unary!(xl_mach_from_pressure_ratio, MachFromPressureRatio);
gas_unary!(xl_mach_from_temperature_ratio, MachFromTemperatureRatio);
gas_unary!(xl_mach_from_density_ratio, MachFromDensityRatio);
gas_unary!(
    xl_mach_from_dynamic_pressure_ratio,
    MachFromDynamicPressureRatio
);
gas_unary!(
    xl_critical_pressure_coefficient,
    CriticalPressureCoefficient
);
gas_binary!(xl_dynamic_pressure, DynamicPressure);
gas_binary!(xl_total_pressure, TotalPressure);
gas_binary!(xl_static_pressure, StaticPressure);
gas_binary!(xl_total_temperature, TotalTemperature);
gas_binary!(xl_static_temperature, StaticTemperature);
gas_binary!(xl_pressure_coefficient, PressureCoefficient);
isa_unary!(xl_isa_temperature, IsaTemperature);
isa_unary!(xl_isa_pressure, IsaPressure);
isa_unary!(xl_isa_density, IsaDensity);
isa_unary!(xl_isa_speed_of_sound, IsaSpeedOfSound);
isa_unary!(xl_isa_dynamic_viscosity, IsaDynamicViscosity);
isa_unary!(xl_isa_kinematic_viscosity, IsaKinematicViscosity);
isa_unary!(xl_isa_thermal_conductivity, IsaThermalConductivity);
isa_unary!(
    xl_isa_sonic_unit_reynolds_number,
    IsaSonicUnitReynoldsNumber
);
unit_unary!(xl_isa_pressure_altitude, IsaPressureAltitude);
unit_unary!(xl_geometric_to_geopotential, GeometricToGeopotential);
unit_unary!(xl_geopotential_to_geometric, GeopotentialToGeometric);

udf!(xl_speed_of_sound, (temperature, gamma, gas_constant), {
    let mut options = gas(gamma)?;
    options.gas_constant = optional_num(gas_constant, options.gas_constant)?;
    if options.gas_constant <= 0.0 {
        return Err(XLERR_NUM);
    }
    scalar_query(Scalar::SpeedOfSound, &[temperature], options)
});

udf!(xl_mach_from_area_ratio, (ratio, branch, gamma), {
    let mut options = gas(gamma)?;
    options.branch = Some(text(branch, None)?.parse().map_err(error_code)?);
    scalar_query(Scalar::MachFromAreaRatio, &[ratio], options)
});

udf!(
    xl_isa_reynolds_number,
    (altitude, mach, length, unit, kind, delta_t),
    {
        let mut options = isa_options(unit, kind, delta_t)?;
        options.length = optional_num(length, options.length)?;
        if options.length <= 0.0 {
            return Err(XLERR_NUM);
        }
        scalar_query(Scalar::IsaReynoldsNumber, &[altitude, mach], options)
    }
);

udf!(xl_isa, (altitude, unit, kind, delta_t), {
    let options = isa_options(unit, kind, delta_t)?;
    let altitudes = Matrix::read(altitude)?;
    if altitudes.rows != 1 && altitudes.cols != 1 {
        return Err(XLERR_VALUE);
    }
    let rows = altitudes.cells.len();
    let mut result = Vec::new();
    result
        .try_reserve_exact(size(rows, 8)?)
        .map_err(|_| XLERR_NUM)?;
    for altitude in altitudes.cells {
        let state = number(altitude).and_then(|h| {
            atmosphere::isa_with_delta_t(
                options.unit.to_metres(h),
                options.altitude_type,
                options.delta_t,
            )
            .map_err(error_code)
        });
        match state {
            Ok(state) => result.extend(state.as_array().into_iter().map(XLOPER12::from_f64)),
            Err(code) => result.extend((0..8).map(|_| XLOPER12::from_err(code))),
        }
    }
    output(result, rows, 8)
});

udf!(xl_interp1d, (query, x_data, y_data, method, extrap), {
    let x = Matrix::read(x_data)?.vector()?;
    let y = Matrix::read(y_data)?.vector()?;
    let method = text(method, Some("linear"))?.parse().map_err(error_code)?;
    let extrap = extrapolation(extrap)?;
    let f = Interpolator1D::new(&x, &y, method, extrap).map_err(error_code)?;
    broadcast(&[Matrix::read(query)?], |q| {
        f.evaluate(q[0]).map_err(error_code)
    })
});

udf!(xl_interp2d, (x, y, x_data, y_data, values, extrap), {
    let xs = Matrix::read(x_data)?.vector()?;
    let ys = Matrix::read(y_data)?.vector()?;
    let matrix = Matrix::read(values)?;
    if matrix.rows != ys.len() || matrix.cols != xs.len() {
        return Err(XLERR_VALUE);
    }
    let grid = GridInterpolator::new(&[&xs, &ys], &matrix.numeric()?, extrapolation(extrap)?)
        .map_err(error_code)?;
    grid_query(&grid, &[x, y])
});

udf!(
    xl_interp3d,
    (x, y, z, x_data, y_data, z_data, values, extrap),
    {
        let xs = Matrix::read(x_data)?.vector()?;
        let ys = Matrix::read(y_data)?.vector()?;
        let zs = Matrix::read(z_data)?.vector()?;
        let matrix = Matrix::read(values)?;
        if matrix.rows != ys.len().checked_mul(zs.len()).ok_or(XLERR_VALUE)?
            || matrix.cols != xs.len()
        {
            return Err(XLERR_VALUE);
        }
        let grid =
            GridInterpolator::new(&[&xs, &ys, &zs], &matrix.numeric()?, extrapolation(extrap)?)
                .map_err(error_code)?;
        grid_query(&grid, &[x, y, z])
    }
);

udf!(
    xl_interpn,
    (points, grid_axes, axis_lengths, values, extrap),
    {
        let points = Matrix::read(points)?;
        let axes = Matrix::read(grid_axes)?;
        let lengths = Matrix::read(axis_lengths)?.vector()?;
        if !(1..=16).contains(&lengths.len())
            || axes.cols != lengths.len()
            || points.cols != lengths.len()
        {
            return Err(XLERR_VALUE);
        }
        let mut axis_data = Vec::with_capacity(lengths.len());
        for (col, &len) in lengths.iter().enumerate() {
            if len < 2.0 || len > axes.rows as f64 || len.fract() != 0.0 {
                return Err(XLERR_VALUE);
            }
            let n = len as usize;
            let mut axis = Vec::with_capacity(n);
            for row in 0..axes.rows {
                let cell = axes.at(row, col);
                if row < n {
                    axis.push(number(cell).map_err(|_| XLERR_VALUE)?);
                } else if !blank(cell) {
                    return Err(XLERR_VALUE);
                }
            }
            axis_data.push(axis);
        }
        let axes: Vec<_> = axis_data.iter().map(Vec::as_slice).collect();
        let values = Matrix::read(values)?.vector()?;
        let grid =
            GridInterpolator::new(&axes, &values, extrapolation(extrap)?).map_err(error_code)?;
        let mut result = Vec::with_capacity(points.rows);
        for row in points.cells.chunks_exact(points.cols) {
            let q = row.iter().map(number).collect::<XResult<Vec<_>>>();
            result.push(result_cell(
                q.and_then(|q| grid.evaluate(&q).map_err(error_code)),
            ));
        }
        output(result, points.rows, 1)
    }
);

// Registration is explicit because every query accepts a scalar or XLOPER12
// array, including arrays of mixed value and error cells.
const REGISTRATIONS: &[(&str, &str, &str, &str)] = &[
    (
        "xl_pressure_ratio",
        "QQQ$",
        "AEROLIB.PRESSURE_RATIO",
        "mach, gamma",
    ),
    (
        "xl_temperature_ratio",
        "QQQ$",
        "AEROLIB.TEMPERATURE_RATIO",
        "mach, gamma",
    ),
    (
        "xl_density_ratio",
        "QQQ$",
        "AEROLIB.DENSITY_RATIO",
        "mach, gamma",
    ),
    ("xl_area_ratio", "QQQ$", "AEROLIB.AREA_RATIO", "mach, gamma"),
    (
        "xl_dynamic_pressure_ratio",
        "QQQ$",
        "AEROLIB.DYNAMIC_PRESSURE_RATIO",
        "mach, gamma",
    ),
    (
        "xl_mass_flow_parameter",
        "QQQ$",
        "AEROLIB.MASS_FLOW_PARAMETER",
        "mach, gamma",
    ),
    (
        "xl_mach_from_pressure_ratio",
        "QQQ$",
        "AEROLIB.MACH_FROM_PRESSURE_RATIO",
        "ratio, gamma",
    ),
    (
        "xl_mach_from_temperature_ratio",
        "QQQ$",
        "AEROLIB.MACH_FROM_TEMPERATURE_RATIO",
        "ratio, gamma",
    ),
    (
        "xl_mach_from_density_ratio",
        "QQQ$",
        "AEROLIB.MACH_FROM_DENSITY_RATIO",
        "ratio, gamma",
    ),
    (
        "xl_mach_from_dynamic_pressure_ratio",
        "QQQ$",
        "AEROLIB.MACH_FROM_DYNAMIC_PRESSURE_RATIO",
        "ratio, gamma",
    ),
    (
        "xl_critical_pressure_coefficient",
        "QQQ$",
        "AEROLIB.CRITICAL_PRESSURE_COEFFICIENT",
        "mach_inf, gamma",
    ),
    (
        "xl_dynamic_pressure",
        "QQQQ$",
        "AEROLIB.DYNAMIC_PRESSURE",
        "pressure, mach, gamma",
    ),
    (
        "xl_total_pressure",
        "QQQQ$",
        "AEROLIB.TOTAL_PRESSURE",
        "pressure, mach, gamma",
    ),
    (
        "xl_static_pressure",
        "QQQQ$",
        "AEROLIB.STATIC_PRESSURE",
        "total_pressure, mach, gamma",
    ),
    (
        "xl_total_temperature",
        "QQQQ$",
        "AEROLIB.TOTAL_TEMPERATURE",
        "temperature, mach, gamma",
    ),
    (
        "xl_static_temperature",
        "QQQQ$",
        "AEROLIB.STATIC_TEMPERATURE",
        "total_temperature, mach, gamma",
    ),
    (
        "xl_pressure_coefficient",
        "QQQQ$",
        "AEROLIB.PRESSURE_COEFFICIENT",
        "mach_inf, mach_local, gamma",
    ),
    (
        "xl_isa_temperature",
        "QQQQQ$",
        "AEROLIB.ISA_TEMPERATURE",
        "altitude, unit, altitude_type, delta_t",
    ),
    (
        "xl_isa_pressure",
        "QQQQQ$",
        "AEROLIB.ISA_PRESSURE",
        "altitude, unit, altitude_type, delta_t",
    ),
    (
        "xl_isa_density",
        "QQQQQ$",
        "AEROLIB.ISA_DENSITY",
        "altitude, unit, altitude_type, delta_t",
    ),
    (
        "xl_isa_speed_of_sound",
        "QQQQQ$",
        "AEROLIB.ISA_SPEED_OF_SOUND",
        "altitude, unit, altitude_type, delta_t",
    ),
    (
        "xl_isa_dynamic_viscosity",
        "QQQQQ$",
        "AEROLIB.ISA_DYNAMIC_VISCOSITY",
        "altitude, unit, altitude_type, delta_t",
    ),
    (
        "xl_isa_kinematic_viscosity",
        "QQQQQ$",
        "AEROLIB.ISA_KINEMATIC_VISCOSITY",
        "altitude, unit, altitude_type, delta_t",
    ),
    (
        "xl_isa_thermal_conductivity",
        "QQQQQ$",
        "AEROLIB.ISA_THERMAL_CONDUCTIVITY",
        "altitude, unit, altitude_type, delta_t",
    ),
    (
        "xl_isa_sonic_unit_reynolds_number",
        "QQQQQ$",
        "AEROLIB.ISA_SONIC_UNIT_REYNOLDS_NUMBER",
        "altitude, unit, altitude_type, delta_t",
    ),
    (
        "xl_isa_pressure_altitude",
        "QQQ$",
        "AEROLIB.ISA_PRESSURE_ALTITUDE",
        "pressure, unit",
    ),
    (
        "xl_geometric_to_geopotential",
        "QQQ$",
        "AEROLIB.GEOMETRIC_TO_GEOPOTENTIAL",
        "altitude, unit",
    ),
    (
        "xl_geopotential_to_geometric",
        "QQQ$",
        "AEROLIB.GEOPOTENTIAL_TO_GEOMETRIC",
        "altitude, unit",
    ),
    (
        "xl_speed_of_sound",
        "QQQQ$",
        "AEROLIB.SPEED_OF_SOUND",
        "temperature, gamma, gas_constant",
    ),
    (
        "xl_mach_from_area_ratio",
        "QQQQ$",
        "AEROLIB.MACH_FROM_AREA_RATIO",
        "ratio, branch, gamma",
    ),
    (
        "xl_isa_reynolds_number",
        "QQQQQQQ$",
        "AEROLIB.ISA_REYNOLDS_NUMBER",
        "altitude, mach, length, unit, altitude_type, delta_t",
    ),
    (
        "xl_isa",
        "QQQQQ$",
        "AEROLIB.ISA",
        "altitude, unit, altitude_type, delta_t",
    ),
    (
        "xl_interp1d",
        "QQQQQQ$",
        "AEROLIB.INTERP1D",
        "x_query, x_data, y_data, method, extrapolation",
    ),
    (
        "xl_interp2d",
        "QQQQQQQ$",
        "AEROLIB.INTERP2D",
        "x, y, x_data, y_data, values, extrapolation",
    ),
    (
        "xl_interp3d",
        "QQQQQQQQQ$",
        "AEROLIB.INTERP3D",
        "x, y, z, x_data, y_data, z_data, values, extrapolation",
    ),
    (
        "xl_interpn",
        "QQQQQQ$",
        "AEROLIB.INTERPN",
        "query_points, grid_axes, axis_lengths, values, extrapolation",
    ),
];

#[no_mangle]
pub extern "system" fn xlAutoOpen() -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        let reg = Reg::new();
        for &(symbol, types, name, args) in REGISTRATIONS {
            if reg
                .add(symbol, types, name, args, "Aerolib", name, &[])
                .is_err()
            {
                return 0;
            }
        }
        1
    }))
    .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::ManuallyDrop;

    fn input(cells: &mut [XLOPER12], rows: i32, cols: i32) -> XLOPER12 {
        assert_eq!(cells.len(), (rows * cols) as usize);
        XLOPER12 {
            xltype: XLTYPE_MULTI,
            val: XLOPER12Val {
                array: ManuallyDrop::new(XLOPER12Array {
                    rows,
                    columns: cols,
                    lparray: cells.as_mut_ptr(),
                }),
            },
        }
    }

    struct Owned(Return);
    impl Owned {
        fn matrix(&self) -> Matrix<'_> {
            assert!(!self.0.is_null());
            Matrix::read(unsafe { &*self.0 }).unwrap()
        }
    }
    impl Drop for Owned {
        fn drop(&mut self) {
            xlAutoFree12(self.0);
        }
    }

    #[test]
    fn optional_gamma_legacy_abi() {
        let mach = XLOPER12::from_f64(0.8);
        for gamma in [
            XLOPER12::missing(),
            XLOPER12::nil(),
            XLOPER12::from_f64(1.4),
        ] {
            let result = Owned(xl_pressure_ratio(&mach, &gamma));
            assert!(
                (number(&result.matrix().cells[0]).unwrap() - 1.5243400095586486).abs() < 1e-12
            );
        }
        for gamma in [0.0, 1.0] {
            let result = Owned(xl_pressure_ratio(&mach, &XLOPER12::from_f64(gamma)));
            assert_eq!(number(&result.matrix().cells[0]), Err(XLERR_NUM));
        }
        let result = Owned(xl_pressure_ratio(&mach, &XLOPER12::from_f64(1.67)));
        let expected = aerolib_core::isentropic::pressure_ratio(0.8, 1.67).unwrap();
        assert!((number(&result.matrix().cells[0]).unwrap() - expected).abs() < 1e-12);
    }

    #[test]
    fn pressure_ratio_spill_and_individual_errors() {
        let mut cells = [
            XLOPER12::from_f64(0.0),
            XLOPER12::from_f64(0.8),
            XLOPER12::nil(),
            XLOPER12::from_f64(-1.0),
        ];
        let mach = input(&mut cells, 2, 2);
        let result = Owned(xl_pressure_ratio(&mach, &XLOPER12::missing()));
        let matrix = result.matrix();
        assert_eq!((matrix.rows, matrix.cols), (2, 2));
        assert_eq!(number(&matrix.cells[0]), Ok(1.0));
        assert_eq!(number(&matrix.cells[2]), Err(XLERR_VALUE));
        assert_eq!(number(&matrix.cells[3]), Err(XLERR_NUM));
    }

    #[test]
    fn broadcast_and_isa_state() {
        let mut pressure = [XLOPER12::from_f64(100.0), XLOPER12::from_f64(200.0)];
        let pressure = input(&mut pressure, 2, 1);
        let mut mach = [
            XLOPER12::from_f64(0.0),
            XLOPER12::from_f64(1.0),
            XLOPER12::from_f64(2.0),
        ];
        let mach = input(&mut mach, 1, 3);
        let result = Owned(xl_dynamic_pressure(&pressure, &mach, &XLOPER12::missing()));
        let matrix = result.matrix();
        assert_eq!((matrix.rows, matrix.cols), (2, 3));
        assert_eq!(
            matrix.numeric().unwrap(),
            vec![0.0, 70.0, 280.0, 0.0, 140.0, 560.0]
        );
        let mut heights = [XLOPER12::from_f64(0.0), XLOPER12::from_f64(90_000.0)];
        let heights = input(&mut heights, 1, 2);
        let missing = XLOPER12::missing();
        let result = Owned(xl_isa(&heights, &missing, &missing, &missing));
        let matrix = result.matrix();
        assert_eq!((matrix.rows, matrix.cols), (2, 8));
        assert_eq!(number(&matrix.cells[0]), Ok(288.15));
        assert!((number(&matrix.cells[7]).unwrap() - 23_296_341.566220794).abs() < 1e-5);
        assert!(matrix.cells[8..].iter().all(|v| number(v) == Err(XLERR_NA)));
    }

    #[test]
    fn isa_delta_t_optional_arguments_and_spill() {
        let missing = XLOPER12::missing();
        let height = XLOPER12::from_f64(10000.0);
        let positive = XLOPER12::from_f64(15.0);
        let standard = Owned(xl_isa(&height, &missing, &missing, &missing));
        for zero in [XLOPER12::nil(), XLOPER12::from_f64(0.0)] {
            let result = Owned(xl_isa(&height, &missing, &missing, &zero));
            assert_eq!(
                result.matrix().numeric().unwrap(),
                standard.matrix().numeric().unwrap()
            );
        }
        let result = Owned(xl_isa(&height, &missing, &missing, &positive));
        let matrix = result.matrix();
        assert_eq!((matrix.rows, matrix.cols), (1, 8));
        let state = matrix.numeric().unwrap();
        assert!((state[0] - 238.15).abs() < 1e-12);
        assert_eq!(state[1], standard.matrix().numeric().unwrap()[1]);
        assert!((state[7] - 7781963.528507758).abs() < 1e-5);
        type IsaFn = extern "system" fn(
            *const XLOPER12,
            *const XLOPER12,
            *const XLOPER12,
            *const XLOPER12,
        ) -> Return;
        let scalar_fns: [IsaFn; 8] = [
            xl_isa_temperature,
            xl_isa_pressure,
            xl_isa_density,
            xl_isa_speed_of_sound,
            xl_isa_dynamic_viscosity,
            xl_isa_kinematic_viscosity,
            xl_isa_thermal_conductivity,
            xl_isa_sonic_unit_reynolds_number,
        ];
        for (function, expected) in scalar_fns.into_iter().zip(&state) {
            let value = Owned(function(&height, &missing, &missing, &positive));
            assert_eq!(number(&value.matrix().cells[0]), Ok(*expected));
        }
        let re = Owned(xl_isa_reynolds_number(
            &height,
            &XLOPER12::from_f64(0.8),
            &XLOPER12::from_f64(2.0),
            &missing,
            &missing,
            &positive,
        ));
        assert!((number(&re.matrix().cells[0]).unwrap() - state[7] * 1.6).abs() < 1e-5);

        let mut heights = [XLOPER12::from_f64(0.0), height];
        let heights = input(&mut heights, 2, 1);
        let negative = XLOPER12::from_f64(-230.0);
        let result = Owned(xl_isa(&heights, &missing, &missing, &negative));
        let matrix = result.matrix();
        assert_eq!((matrix.rows, matrix.cols), (2, 8));
        assert!((number(&matrix.cells[0]).unwrap() - 58.15).abs() < 1e-12);
        assert!(matrix.cells[8..]
            .iter()
            .all(|v| number(v) == Err(XLERR_NUM)));
        let result = Owned(xl_isa_temperature(&heights, &missing, &missing, &negative));
        let matrix = result.matrix();
        assert_eq!((matrix.rows, matrix.cols), (2, 1));
        assert_eq!(number(&matrix.cells[1]), Err(XLERR_NUM));
        let result = Owned(xl_isa_temperature(&heights, &missing, &missing, &heights));
        assert_eq!(number(&result.matrix().cells[0]), Err(XLERR_VALUE));
    }

    #[test]
    fn interpolation_spill() {
        let mut x = [XLOPER12::from_f64(0.0), XLOPER12::from_f64(1.0)];
        let x = input(&mut x, 2, 1);
        let mut y = [XLOPER12::from_f64(0.0), XLOPER12::from_f64(2.0)];
        let y = input(&mut y, 1, 2);
        let mut q = [
            XLOPER12::from_f64(0.5),
            XLOPER12::from_f64(1.1),
            XLOPER12::from_err(XLERR_NA),
        ];
        let q = input(&mut q, 3, 1);
        let missing = XLOPER12::missing();
        let result = Owned(xl_interp1d(&q, &x, &y, &missing, &missing));
        let matrix = result.matrix();
        assert_eq!((matrix.rows, matrix.cols), (3, 1));
        assert_eq!(number(&matrix.cells[0]), Ok(1.0));
        assert_eq!(number(&matrix.cells[1]), Err(XLERR_NA));
        assert_eq!(number(&matrix.cells[2]), Err(XLERR_NA));
    }
}
