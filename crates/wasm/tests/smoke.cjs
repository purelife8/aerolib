const assert = require("node:assert/strict");
const { pressure_ratio } = require("../pkg-node/aerolib_wasm.js");
assert.ok(Math.abs(pressure_ratio(0.8, 1.4) - 1.5243400095586486) < 1e-12);
assert.equal(pressure_ratio(0, 1.4), 1);
assert.equal(pressure_ratio(0.8), pressure_ratio(0.8, 1.4));
assert.equal(pressure_ratio(0.8, undefined), pressure_ratio(0.8, 1.4));
assert.ok(Math.abs(pressure_ratio(0.8, 1.67) - Math.pow(1 + 0.67 / 2 * 0.8 ** 2, 1.67 / 0.67)) < 1e-12);
assert.throws(() => pressure_ratio(0.8, 0));
assert.throws(() => pressure_ratio(-1, 1.4));
assert.throws(() => pressure_ratio(0.8, 1));
console.log("WASM smoke test passed");

const api = require("../pkg-node/aerolib_wasm.js");
const near = (a,b,tol=1e-12) => assert.ok(Math.abs(a-b) <= tol*Math.max(1,Math.abs(b)), `${a} != ${b}`);
near(api.critical_pressure_coefficient(0.8), -.4346404791552307);
near(api.isa(0).sonic_unit_reynolds_number, 23296341.566220794);
near(api.isa_pressure_altitude(api.isa_pressure(10000)), 10000);
near(api.isa_temperature(10000/.3048, "ft"), 223.15);
near(api.isa_reynolds_number(0,.5,2), 23296341.566220794);
assert.equal(api.isa_batch(new Float64Array([0,10000])).length, 16);
const fields = ["temperature", "pressure", "density", "speed_of_sound", "dynamic_viscosity",
    "kinematic_viscosity", "thermal_conductivity", "sonic_unit_reynolds_number"];
const standard = api.isa(10000);
assert.deepEqual(api.isa(10000, undefined, undefined, 0), standard);
for (const [deltaT, expectedRe] of [[-15, 9310008.010854242], [15, 7781963.528507758]]) {
    const adjusted = api.isa(10000, undefined, undefined, deltaT);
    near(adjusted.temperature, 223.15 + deltaT);
    assert.equal(adjusted.pressure, standard.pressure);
    near(adjusted.sonic_unit_reynolds_number, expectedRe);
    const batch = api.isa_batch([0,10000], "m", "geopotential", deltaT);
    assert.ok(batch instanceof Float64Array);
    assert.equal(batch.length, 16);
    for (const [i, field] of fields.entries()) {
        assert.equal(api["isa_" + field](10000, undefined, undefined, deltaT), adjusted[field]);
        assert.deepEqual(
            Array.from(api["isa_" + field + "_batch"]([0,10000], "m", "geopotential", deltaT)),
            [batch[i], batch[8+i]],
        );
    }
    near(api.isa_reynolds_number(10000,.8,2,undefined,undefined,deltaT), 1.6*expectedRe);
    const reBatch = api.isa_reynolds_number_batch([0,.8,10000,.5],undefined,"m","geopotential",deltaT);
    near(reBatch[0], batch[7]*.8);
    near(reBatch[1], batch[15]*.5);
    near(api.isa_temperature(10000/.3048,"ft",undefined,deltaT), adjusted.temperature);
    near(api.isa_temperature(api.geopotential_to_geometric(10000),"m","geometric",deltaT), adjusted.temperature);
    near(api.isa_pressure_altitude(adjusted.pressure), 10000);
}
for (const value of [NaN, Infinity, -Infinity, -288.15, -300]) {
    assert.throws(() => api.isa(0, undefined, undefined, value), RangeError);
    assert.throws(() => api.isa_temperature(0, undefined, undefined, value), RangeError);
    assert.throws(() => api.isa_pressure(0, undefined, undefined, value), RangeError);
}
assert.throws(() => api.isa_batch([0,10000], undefined, undefined, -230), /query 1/);
assert.ok(api.critical_pressure_coefficient_batch([.8,1]) instanceof Float64Array);
near(api.mach_from_area_ratio(api.area_ratio(2), "supersonic"), 2, 1e-10);
const x = [0,1,2,3,4], y = x.map(v => 2*v+1);
for (const method of ["linear", "cubic", "pchip", "akima", "makima"]) {
    const result = api.interp1d_batch([.5,1.5,2.5], x,y,method);
    assert.ok(result instanceof Float64Array);
    assert.deepEqual(Array.from(result),[2,4,6]);
}
near(api.interp2d(.5,.5,[0,1],[0,1],[0,1,2,3]),1.5);
near(api.interp3d(.5,.5,.5,[0,1],[0,1],[0,1],[0,1,2,3,4,5,6,7]),3.5);
near(api.interpn([.5,.5], [[0,1],new Float64Array([0,1])],[0,1,2,3]),1.5);
assert.deepEqual(Array.from(api.interpn_batch([0,0,.5,.5], [[0,1],[0,1]],[0,1,2,3])),[0,1.5]);
assert.throws(() => api.interp1d_batch([0,6], x,y), /query 1/);
console.log("WASM v0.1.0 specification smoke test passed");
