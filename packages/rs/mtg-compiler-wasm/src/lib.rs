//! Thin WASM facade — JSON in / JSON out. No divergent compile logic.

use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = compileJson)]
pub fn compile_json(oracle_json: &str) -> Result<String, JsValue> {
    mtg_compiler::compile_json(oracle_json).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen(js_name = validateJson)]
pub fn validate_json(game_line_json: &str) -> Result<(), JsValue> {
    mtg_compiler::validate_json(game_line_json).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen(js_name = irVersion)]
pub fn ir_version() -> String {
    mtg_compiler::IR_VERSION.to_string()
}
