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
