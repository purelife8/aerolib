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
