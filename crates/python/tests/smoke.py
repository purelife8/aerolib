import math
import aerolib

assert math.isclose(aerolib.pressure_ratio(0.8, 1.4), 1.5243400095586486, rel_tol=1e-12)
assert aerolib.pressure_ratio(0.0, 1.4) == 1.0
for mach, gamma in [(-1.0, 1.4), (0.8, 1.0), (math.nan, 1.4)]:
    try:
        aerolib.pressure_ratio(mach, gamma)
    except ValueError:
        pass
    else:
        raise AssertionError("Expected ValueError")
print("Python smoke test passed")
