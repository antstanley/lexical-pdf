use lexical_pdf::config::{Color, HeaderFooter, PdfConfig};
use lexical_pdf::lexical::types::EditorState;

#[test]
fn generate_pdf_simple_paragraph() {
    let json = include_str!("fixtures/simple-paragraph.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert!(bytes.len() > 100);
    assert_eq!(&bytes[..5], b"%PDF-");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("%%EOF"));
    assert!(text.contains("xref"));
}

#[test]
fn generate_pdf_heading() {
    let json = include_str!("fixtures/heading.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert!(bytes.len() > 100);
    assert_eq!(&bytes[..5], b"%PDF-");
}

#[test]
fn generate_pdf_formatted_text() {
    let json = include_str!("fixtures/formatted-text.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert!(bytes.len() > 100);
    assert_eq!(&bytes[..5], b"%PDF-");
    // Should have multiple font references for bold/italic
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Type /Font"));
}

#[test]
fn generate_pdf_with_code_block() {
    let json = include_str!("fixtures/code-block.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert!(bytes.len() > 100);
    assert_eq!(&bytes[..5], b"%PDF-");
}

#[test]
fn generate_pdf_with_list() {
    let json = include_str!("fixtures/list-bullet.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert!(bytes.len() > 100);
    assert_eq!(&bytes[..5], b"%PDF-");
}

#[test]
fn generate_pdf_with_quote() {
    let json = include_str!("fixtures/quote.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert!(bytes.len() > 100);
    assert_eq!(&bytes[..5], b"%PDF-");
}

#[test]
fn generate_pdf_with_hr() {
    let json = include_str!("fixtures/horizontal-rule.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert!(bytes.len() > 100);
    assert_eq!(&bytes[..5], b"%PDF-");
}

#[test]
fn generate_pdf_from_json_api() {
    let json = include_str!("fixtures/simple-paragraph.json");
    let bytes = lexical_pdf::generate_pdf_from_json(json).unwrap();
    assert!(bytes.len() > 100);
    assert_eq!(&bytes[..5], b"%PDF-");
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
    assert!(bytes.len() > 100);
    assert_eq!(&bytes[..5], b"%PDF-");
    // Footer content is in a compressed stream, so we just verify it generates
}
