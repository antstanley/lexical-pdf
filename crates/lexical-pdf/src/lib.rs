pub mod config;
pub mod layout;
pub mod lexical;
pub mod pdf;

#[cfg(feature = "wasm")]
mod wasm;

/// Returns the library version string.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Generate PDF bytes from a Lexical EditorState and config.
pub fn generate_pdf(
    doc: &lexical::types::EditorState,
    config: &config::PdfConfig,
) -> Result<Vec<u8>, String> {
    // 1. Walk the Lexical tree → layout elements
    let elements = lexical::walker::walk(doc);

    // 2. Paginate → pages with positioned boxes
    let pages = layout::pagination::paginate(&elements, config);

    // 3. Render pages → PDF bytes
    pdf::render::render(&pages, config)
}

/// Generate PDF bytes from a JSON string.
/// Takes a Lexical EditorState JSON string and optional config JSON.
pub fn generate_pdf_from_json(json: &str) -> Result<Vec<u8>, String> {
    let state: lexical::types::EditorState =
        serde_json::from_str(json).map_err(|e| format!("JSON parse error: {}", e))?;
    let config = config::PdfConfig::default();
    generate_pdf(&state, &config)
}
