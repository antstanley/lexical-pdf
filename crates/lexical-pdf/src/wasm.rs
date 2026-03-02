use wasm_bindgen::prelude::*;
use crate::config::PdfConfig;
use crate::lexical::types::EditorState;

#[wasm_bindgen]
pub fn version() -> String {
    crate::version().to_string()
}

#[wasm_bindgen]
pub fn generate_pdf(json: &str) -> Result<Vec<u8>, JsValue> {
    #[cfg(feature = "wasm")]
    console_error_panic_hook::set_once();

    // Parse the combined JSON payload from the TS wrapper
    let payload: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| JsValue::from_str(&format!("JSON parse error: {}", e)))?;

    let doc: EditorState = serde_json::from_value(
        payload.get("doc").cloned().unwrap_or(serde_json::Value::Null)
    )
    .map_err(|e| JsValue::from_str(&format!("Invalid document: {}", e)))?;

    let config: PdfConfig = payload
        .get("config")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();

    crate::generate_pdf(&doc, &config)
        .map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn default_config() -> Result<JsValue, JsValue> {
    let config = PdfConfig::default();
    serde_wasm_bindgen::to_value(&config)
        .map_err(|e| JsValue::from_str(&format!("Config serialization error: {}", e)))
}
