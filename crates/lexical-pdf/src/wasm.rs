use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn version() -> String {
    crate::version().to_string()
}

#[wasm_bindgen]
pub fn generate_pdf(json: &str) -> Result<Vec<u8>, JsValue> {
    #[cfg(feature = "wasm")]
    console_error_panic_hook::set_once();

    crate::generate_pdf_from_json(json).map_err(|e| JsValue::from_str(&e))
}
