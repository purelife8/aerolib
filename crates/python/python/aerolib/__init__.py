"""Aerodynamic and scientific routines backed by the shared Rust core.

All dimensional quantities are SI except explicitly selected altitude units.
ISA functions accept a scalar delta_t in K (default zero), at fixed ISA pressure.
Numeric arrays are evaluated in a single native batch, with NumPy shapes
preserved. Grid values are ordered (..., z, y, x), i.e. x varies fastest.
"""
from dataclasses import dataclass

import numpy as np

from . import _aerolib as _native


def _array(value):
    array = np.asarray(value)
    if array.dtype.kind not in "iuf":
        raise TypeError("expected real numeric data")
    return array.astype(np.float64, copy=False)


def _vector(value):
    array = _array(value)
    if array.ndim != 1:
        raise ValueError("expected a one-dimensional data vector")
    return array


def _broadcast(*queries):
    return np.broadcast_arrays(*(_array(q) for q in queries))


def _packed(arrays):
    # Each row of the native buffer is one query.
    return np.stack(arrays, axis=-1).ravel().tolist()


def _result(values, shape):
    array = np.asarray(values, dtype=np.float64).reshape(shape)
    return float(array) if array.ndim == 0 else array


def _scalar(name, *queries, **options):
    arrays = _broadcast(*queries)
    values = _native.scalar_batch(name, _packed(arrays), **options)
    return _result(values, arrays[0].shape)


def pressure_ratio(mach, gamma=1.4):
    """Total-to-static pressure ratio p0/p."""
    return _scalar("pressure_ratio", mach, gamma=gamma)


def temperature_ratio(mach, gamma=1.4):
    """Total-to-static temperature ratio T0/T."""
    return _scalar("temperature_ratio", mach, gamma=gamma)


def density_ratio(mach, gamma=1.4):
    """Total-to-static density ratio rho0/rho."""
    return _scalar("density_ratio", mach, gamma=gamma)


def area_ratio(mach, gamma=1.4):
    """Area ratio A/A* for positive Mach."""
    return _scalar("area_ratio", mach, gamma=gamma)


def dynamic_pressure_ratio(mach, gamma=1.4):
    """Dynamic pressure ratio q/p."""
    return _scalar("dynamic_pressure_ratio", mach, gamma=gamma)


def mass_flow_parameter(mach, gamma=1.4):
    """Dimensionless mass flow parameter."""
    return _scalar("mass_flow_parameter", mach, gamma=gamma)


def mach_from_pressure_ratio(ratio, gamma=1.4):
    """Mach from total pressure ratio."""
    return _scalar("mach_from_pressure_ratio", ratio, gamma=gamma)


def mach_from_temperature_ratio(ratio, gamma=1.4):
    """Mach from total temperature ratio."""
    return _scalar("mach_from_temperature_ratio", ratio, gamma=gamma)


def mach_from_density_ratio(ratio, gamma=1.4):
    """Mach from total density ratio."""
    return _scalar("mach_from_density_ratio", ratio, gamma=gamma)


def mach_from_dynamic_pressure_ratio(ratio, gamma=1.4):
    """Mach from dynamic pressure ratio."""
    return _scalar("mach_from_dynamic_pressure_ratio", ratio, gamma=gamma)


def critical_pressure_coefficient(mach_inf, gamma=1.4):
    """Critical pressure coefficient (local Mach 1)."""
    return _scalar("critical_pressure_coefficient", mach_inf, gamma=gamma)


def dynamic_pressure(pressure, mach, gamma=1.4):
    """Dynamic pressure, Pa."""
    return _scalar("dynamic_pressure", pressure, mach, gamma=gamma)


def total_pressure(pressure, mach, gamma=1.4):
    """Total pressure, Pa."""
    return _scalar("total_pressure", pressure, mach, gamma=gamma)


def static_pressure(total_pressure, mach, gamma=1.4):
    """Static pressure, Pa."""
    return _scalar("static_pressure", total_pressure, mach, gamma=gamma)


def total_temperature(temperature, mach, gamma=1.4):
    """Total temperature, K."""
    return _scalar("total_temperature", temperature, mach, gamma=gamma)


def static_temperature(total_temperature, mach, gamma=1.4):
    """Static temperature, K."""
    return _scalar("static_temperature", total_temperature, mach, gamma=gamma)


def pressure_coefficient(mach_inf, mach_local, gamma=1.4):
    """Pressure coefficient at equal stagnation pressure."""
    return _scalar("pressure_coefficient", mach_inf, mach_local, gamma=gamma)


def mach_from_area_ratio(ratio, branch, gamma=1.4):
    """Mach from area ratio, with an explicit subsonic or supersonic branch."""
    return _scalar("mach_from_area_ratio", ratio, gamma=gamma, branch=branch)


def speed_of_sound(temperature, gamma=1.4, gas_constant=287.05287):
    """Speed of sound in m/s; temperature in K."""
    return _scalar("speed_of_sound", temperature, gamma=gamma, gas_constant=gas_constant)


def isa_temperature(altitude, unit="m", altitude_type="geopotential", delta_t=0.0):
    """ISA temperature."""
    return _scalar("isa_temperature", altitude, unit=unit, altitude_type=altitude_type, delta_t=delta_t)


def isa_pressure(altitude, unit="m", altitude_type="geopotential", delta_t=0.0):
    """ISA pressure."""
    return _scalar("isa_pressure", altitude, unit=unit, altitude_type=altitude_type, delta_t=delta_t)


def isa_density(altitude, unit="m", altitude_type="geopotential", delta_t=0.0):
    """ISA density."""
    return _scalar("isa_density", altitude, unit=unit, altitude_type=altitude_type, delta_t=delta_t)


def isa_speed_of_sound(altitude, unit="m", altitude_type="geopotential", delta_t=0.0):
    """ISA speed of sound."""
    return _scalar("isa_speed_of_sound", altitude, unit=unit, altitude_type=altitude_type, delta_t=delta_t)


def isa_dynamic_viscosity(altitude, unit="m", altitude_type="geopotential", delta_t=0.0):
    """ISA dynamic viscosity."""
    return _scalar("isa_dynamic_viscosity", altitude, unit=unit, altitude_type=altitude_type, delta_t=delta_t)


def isa_kinematic_viscosity(altitude, unit="m", altitude_type="geopotential", delta_t=0.0):
    """ISA kinematic viscosity."""
    return _scalar("isa_kinematic_viscosity", altitude, unit=unit, altitude_type=altitude_type, delta_t=delta_t)


def isa_thermal_conductivity(altitude, unit="m", altitude_type="geopotential", delta_t=0.0):
    """ISA thermal conductivity."""
    return _scalar("isa_thermal_conductivity", altitude, unit=unit, altitude_type=altitude_type, delta_t=delta_t)


def isa_sonic_unit_reynolds_number(altitude, unit="m", altitude_type="geopotential", delta_t=0.0):
    """ISA sonic unit reynolds number."""
    return _scalar("isa_sonic_unit_reynolds_number", altitude, unit=unit, altitude_type=altitude_type, delta_t=delta_t)


def isa_reynolds_number(altitude, mach, length=1.0, unit="m", altitude_type="geopotential", delta_t=0.0):
    """Reynolds number at altitude, Mach, and representative length in metres."""
    return _scalar("isa_reynolds_number", altitude, mach, length=length, unit=unit, altitude_type=altitude_type, delta_t=delta_t)


def isa_pressure_altitude(pressure, unit="m"):
    """ISA geopotential pressure altitude."""
    return _scalar("isa_pressure_altitude", pressure, unit=unit)


def geometric_to_geopotential(altitude, unit="m"):
    """Convert geometric altitude to geopotential altitude."""
    return _scalar("geometric_to_geopotential", altitude, unit=unit)


def geopotential_to_geometric(altitude, unit="m"):
    """Convert geopotential altitude to geometric altitude."""
    return _scalar("geopotential_to_geometric", altitude, unit=unit)


@dataclass(frozen=True)
class AtmosphereState:
    """Scalar ISA properties in the fixed eight-column order."""
    temperature: float
    pressure: float
    density: float
    speed_of_sound: float
    dynamic_viscosity: float
    kinematic_viscosity: float
    thermal_conductivity: float
    sonic_unit_reynolds_number: float


def isa(altitude, unit="m", altitude_type="geopotential", delta_t=0.0):
    """ISA state at fixed pressure altitude, with a scalar temperature offset in K.

    Return an AtmosphereState or (N, 8) ndarray for a one-dimensional altitude list.
    """
    a = _array(altitude)
    if a.ndim > 1:
        raise ValueError("ISA state requires a scalar or altitude vector")
    values = _native.isa_batch(a.ravel().tolist(), unit, altitude_type, delta_t)
    if a.ndim == 0:
        return AtmosphereState(*values)
    return np.asarray(values, dtype=np.float64).reshape(a.size, 8)


class Interpolator1D:
    """Reusable one-dimensional interpolator; methods and extrapolation per specification."""

    def __init__(self, x_data, y_data, method="linear", extrapolation="error"):
        self._inner = _native._Interpolator1D(
            _vector(x_data).tolist(), _vector(y_data).tolist(), method, extrapolation
        )

    def evaluate(self, x_query):
        q = _array(x_query)
        values = self._inner.evaluate(q.ravel().tolist())
        return _result(values, q.shape)

    __call__ = evaluate


def interp1d(x_query, x_data, y_data, method="linear", extrapolation="error"):
    """Interpolate scalar or array queries, preserving their shape."""
    return Interpolator1D(x_data, y_data, method, extrapolation)(x_query)


def _grid(axes, values):
    axes = [_vector(axis) for axis in axes]
    if not 1 <= len(axes) <= 16:
        raise ValueError("grid requires 1 to 16 axes")
    data = _array(values)
    expected = tuple(len(axis) for axis in reversed(axes))
    if data.shape != expected:
        raise ValueError(f"values shape {data.shape} != {expected}")
    return [axis.tolist() for axis in axes], data.ravel().tolist()


def _grid_coordinates(queries, axes, values, extrapolation):
    arrays = _broadcast(*queries)
    axes, values = _grid(axes, values)
    result = _native.grid_batch(_packed(arrays), axes, values, extrapolation)
    return _result(result, arrays[0].shape)


def interp2d(x, y, x_data, y_data, values, extrapolation="error"):
    """Bilinear interpolation; values shape (ny, nx), broadcast queries."""
    return _grid_coordinates((x, y), (x_data, y_data), values, extrapolation)


def interp3d(x, y, z, x_data, y_data, z_data, values, extrapolation="error"):
    """Trilinear interpolation; values shape (nz, ny, nx), broadcast queries."""
    return _grid_coordinates((x, y, z), (x_data, y_data, z_data), values, extrapolation)


def interpn(points, axes, values, extrapolation="error"):
    """Multilinear interpolation; a point of shape (N,) or a (Q, N) point matrix."""
    axes, values = _grid(axes, values)
    q = _array(points)
    if q.ndim not in (1, 2) or q.shape[-1] != len(axes):
        raise ValueError("points must have shape (N,) or (Q, N)")
    result = _native.grid_batch(q.ravel().tolist(), axes, values, extrapolation)
    return _result(result, q.shape[:-1])
