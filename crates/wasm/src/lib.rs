use aerolib_core::isentropic;
use wasm_bindgen::prelude::*;

/// Total-to-static pressure ratio for isentropic perfect-gas flow.
/// Gamma defaults to 1.4 when omitted.
#[wasm_bindgen]
pub fn pressure_ratio(mach: f64, gamma: Option<f64>) -> Result<f64, JsValue> {
    let gamma = gamma.unwrap_or(isentropic::DEFAULT_GAMMA);
    isentropic::pressure_ratio(mach, gamma).map_err(|err| JsValue::from_str(&err.to_string()))
}
