const assert = require("node:assert/strict");
const { pressure_ratio } = require("../pkg-node/aerolib_wasm.js");
assert.ok(Math.abs(pressure_ratio(0.8, 1.4) - 1.5243400095586486) < 1e-12);
assert.equal(pressure_ratio(0, 1.4), 1);
assert.throws(() => pressure_ratio(-1, 1.4));
assert.throws(() => pressure_ratio(0.8, 1));
console.log("WASM smoke test passed");
