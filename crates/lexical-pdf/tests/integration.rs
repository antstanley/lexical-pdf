use lexical_pdf::config::{Color, HeaderFooter, PdfConfig};
use lexical_pdf::lexical::types::EditorState;

/// Verify a PDF has valid structure: header, xref, EOF.
fn assert_valid_pdf(bytes: &[u8]) {
    assert!(bytes.len() > 100, "PDF too small: {} bytes", bytes.len());
    assert_eq!(&bytes[..5], b"%PDF-");
    let text = String::from_utf8_lossy(bytes);
    assert!(text.contains("%%EOF"), "Missing %%EOF");
    assert!(text.contains("xref"), "Missing xref table");
}

/// Generate a PDF from a fixture file and assert it's valid.
fn generate_from_fixture(fixture: &str) -> Vec<u8> {
    let json = std::fs::read_to_string(
        format!("tests/fixtures/{}.json", fixture)
    ).unwrap_or_else(|_| panic!("Missing fixture: {}", fixture));
    let state: EditorState = serde_json::from_str(&json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert_valid_pdf(&bytes);
    bytes
}

// --- Smoke tests for each content type ---

#[test]
fn generate_pdf_simple_paragraph() {
    generate_from_fixture("simple-paragraph");
}

#[test]
fn generate_pdf_heading() {
    generate_from_fixture("heading");
}

#[test]
fn generate_pdf_formatted_text() {
    let bytes = generate_from_fixture("formatted-text");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Type /Font"), "Should have font objects for bold/italic");
}

#[test]
fn generate_pdf_with_code_block() {
    generate_from_fixture("code-block");
}

#[test]
fn generate_pdf_with_list() {
    generate_from_fixture("list-bullet");
}

#[test]
fn generate_pdf_with_quote() {
    generate_from_fixture("quote");
}

#[test]
fn generate_pdf_with_hr() {
    generate_from_fixture("horizontal-rule");
}

#[test]
fn generate_pdf_with_table() {
    let bytes = generate_from_fixture("table-simple");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Type /Font"), "Table text needs font objects");
    assert!(bytes.len() > 2000, "Table PDF should be larger, got {} bytes", bytes.len());
}

// --- Unique integration tests ---

#[test]
fn generate_pdf_from_json_api() {
    let json = include_str!("fixtures/simple-paragraph.json");
    let bytes = lexical_pdf::generate_pdf_from_json(json).unwrap();
    assert_valid_pdf(&bytes);
}

#[test]
fn generate_pdf_empty_document() {
    let json = r#"{"root":{"type":"root","children":[],"direction":null,"format":"","indent":0,"version":1}}"#;
    let state: EditorState = serde_json::from_str(json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert!(bytes.len() > 50);
    assert_eq!(&bytes[..5], b"%PDF-");
}

#[test]
fn generate_pdf_with_metadata() {
    let json = include_str!("fixtures/simple-paragraph.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let mut config = PdfConfig::default();
    config.title = Some("Test Document".into());
    config.author = Some("Test Author".into());
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Title (Test Document)"));
    assert!(text.contains("/Author (Test Author)"));
    assert!(text.contains("/Info"));
}

#[test]
fn generate_pdf_with_custom_footer() {
    let json = include_str!("fixtures/simple-paragraph.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let mut config = PdfConfig::default();
    config.footer = Some(HeaderFooter {
        left: None,
        center: Some("Page {page} of {pages}".into()),
        right: None,
        font_size: 9.0,
        color: Color::GRAY,
    });
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert_valid_pdf(&bytes);
}

#[test]
fn generate_pdf_with_non_ascii() {
    // Exercise WinAnsi encoding with smart quotes, accented chars, em dash
    let json = r#"{"root":{"type":"root","children":[{
        "type":"paragraph","version":1,
        "children":[{"type":"text","version":1,"text":"caf\u00e9 \u201csmart\u201d \u2014 r\u00e9sum\u00e9","format":0,"detail":0,"mode":"normal","style":""}],
        "direction":"ltr","format":"","indent":0,"textFormat":0,"textStyle":""
    }],"direction":"ltr","format":"","indent":0,"version":1}}"#;
    let state: EditorState = serde_json::from_str(json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert_valid_pdf(&bytes);
}

#[test]
fn generate_pdf_from_invalid_json_returns_error() {
    let result = lexical_pdf::generate_pdf_from_json("not valid json{{{");
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("JSON parse error"), "Error should mention JSON: {}", err);
}
