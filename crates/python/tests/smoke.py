import math
import aerolib

assert math.isclose(aerolib.pressure_ratio(0.8, 1.4), 1.5243400095586486, rel_tol=1e-12)
assert aerolib.pressure_ratio(0.0, 1.4) == 1.0
assert aerolib.pressure_ratio(0.8) == aerolib.pressure_ratio(0.8, 1.4)
assert aerolib.pressure_ratio(0.8, None) == aerolib.pressure_ratio(0.8, 1.4)
assert math.isclose(aerolib.pressure_ratio(0.8, gamma=1.67), (1 + 0.67 / 2 * 0.8**2)**(1.67 / 0.67), rel_tol=1e-12)
for mach, gamma in [(-1.0, 1.4), (0.8, 1.0), (0.8, 0.0), (math.nan, 1.4)]:
    try:
        aerolib.pressure_ratio(mach, gamma)
    except ValueError:
        pass
    else:
        raise AssertionError("Expected ValueError")
print("Python smoke test passed")

import numpy as np

assert math.isclose(aerolib.critical_pressure_coefficient(0.8), -0.4346404791552307, abs_tol=1e-12)
np.testing.assert_allclose(aerolib.critical_pressure_coefficient([0.8, 1]), [-0.4346404791552307, 0], atol=1e-12)
state = aerolib.isa(0)
assert math.isclose(state.sonic_unit_reynolds_number, 23296341.566220794, rel_tol=1e-12)
assert aerolib.isa([0, 10000]).shape == (2, 8)
assert math.isclose(aerolib.isa_pressure_altitude(aerolib.isa_pressure(10000)), 10000, abs_tol=1e-6)
assert math.isclose(aerolib.isa_temperature(10000 / .3048, unit="ft"), 223.15)
assert math.isclose(aerolib.isa_reynolds_number(0, .5, 2), state.sonic_unit_reynolds_number)
fields = (
    "temperature", "pressure", "density", "speed_of_sound",
    "dynamic_viscosity", "kinematic_viscosity", "thermal_conductivity",
    "sonic_unit_reynolds_number",
)
standard = aerolib.isa(10000)
assert aerolib.isa(10000, delta_t=0) == standard
for delta_t, expected_re in [(-15, 9310008.010854242), (15, 7781963.528507758)]:
    adjusted = aerolib.isa(10000, delta_t=delta_t)
    assert math.isclose(adjusted.temperature, 223.15 + delta_t, rel_tol=1e-12)
    assert adjusted.pressure == standard.pressure
    assert math.isclose(adjusted.sonic_unit_reynolds_number, expected_re, rel_tol=1e-12)
    array = aerolib.isa([0, 10000], delta_t=delta_t)
    assert array.shape == (2, 8)
    for i, field in enumerate(fields):
        function = getattr(aerolib, "isa_" + field)
        assert function(10000, delta_t=delta_t) == getattr(adjusted, field)
        np.testing.assert_allclose(
            function([0, 10000], delta_t=delta_t), array[:, i], rtol=1e-12, atol=0,
        )
    assert math.isclose(aerolib.isa_reynolds_number(10000, .8, 2, delta_t=delta_t), 1.6 * expected_re, rel_tol=1e-12)
    np.testing.assert_allclose(
        aerolib.isa_reynolds_number([0, 10000], [.8, .5], delta_t=delta_t),
        array[:, 7] * [.8, .5], rtol=1e-12,
    )
    assert math.isclose(aerolib.isa_temperature(10000 / .3048, "ft", delta_t=delta_t), adjusted.temperature)
    geometric = aerolib.geopotential_to_geometric(10000)
    assert math.isclose(aerolib.isa_temperature(geometric, altitude_type="geometric", delta_t=delta_t), adjusted.temperature)
    assert math.isclose(aerolib.isa_pressure_altitude(adjusted.pressure), 10000, abs_tol=1e-6)
for function in (aerolib.isa, aerolib.isa_temperature, aerolib.isa_pressure):
    for invalid in (math.nan, math.inf, -math.inf, -288.15, -300):
        try:
            function(0, delta_t=invalid)
        except ValueError:
            pass
        else:
            raise AssertionError("Expected ValueError for invalid delta_t")
try:
    aerolib.isa([0, 10000], delta_t=-230)
except ValueError as exc:
    assert "query 1" in str(exc)
else:
    raise AssertionError("Expected indexed temperature-domain error")
np.testing.assert_allclose(aerolib.dynamic_pressure([[100], [200]], [0, 1]), [[0, 70], [0, 140]])
assert math.isclose(aerolib.mach_from_area_ratio(aerolib.area_ratio(2), "supersonic"), 2, rel_tol=1e-10)

x = np.array([0, 1, 2, 3, 4], dtype=float)
q = np.array([[.5, 1.5], [2.5, 3.5]])
for method in ("linear", "cubic", "pchip", "akima", "makima"):
    np.testing.assert_allclose(aerolib.interp1d(q, x, 2*x + 1, method), 2*q + 1)
    ip = aerolib.Interpolator1D(x[::-1], (2*x + 1)[::-1], method)
    assert math.isclose(ip(.5), 2)
np.testing.assert_allclose(aerolib.interp2d([0, 1], np.array([[0], [2]]), [0, 1], [0, 2], [[0, 1], [2, 3]]), [[0, 1], [2, 3]])
assert aerolib.interp3d(.5, .5, .5, [0,1], [0,1], [0,1], np.arange(8).reshape(2,2,2)) == 3.5
np.testing.assert_allclose(aerolib.interpn([[0,0,0],[.5,.5,.5]], [[0,1]]*3, np.arange(8).reshape(2,2,2)), [0,3.5])
try:
    aerolib.interp1d([0, 6], x, x)
except ValueError as exc:
    assert "query 1" in str(exc)
else:
    raise AssertionError("expected indexed error")
try:
    aerolib.interp2d(0,0,[0,1],[0,1],np.arange(4))
except ValueError:
    pass
else:
    raise AssertionError("shape error expected")
print("Python v0.1.0 specification smoke test passed")
