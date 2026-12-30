use aerolib_core::isentropic;
use wasm_bindgen::prelude::*;

/// Total-to-static pressure ratio for isentropic perfect-gas flow.
#[wasm_bindgen]
pub fn pressure_ratio(mach: f64, gamma: f64) -> Result<f64, JsValue> {
    isentropic::pressure_ratio(mach, gamma).map_err(|err| JsValue::from_str(&err.to_string()))
}
