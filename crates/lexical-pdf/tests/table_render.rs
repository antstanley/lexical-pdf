use lexical_pdf::config::PdfConfig;
use lexical_pdf::lexical::types::EditorState;

#[test]
fn generate_pdf_with_table() {
    let json = include_str!("fixtures/table-simple.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let config = PdfConfig::default();
    let bytes = lexical_pdf::generate_pdf(&state, &config).unwrap();
    assert!(bytes.len() > 100);
    assert_eq!(&bytes[..5], b"%PDF-");
    // Should contain font references (table text is rendered)
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Type /Font"), "Should contain font objects for table text");
    // Content is compressed, so we can't check for specific operators.
    // Just verify the PDF has reasonable size (table adds content).
    assert!(bytes.len() > 2000, "Table PDF should be larger than empty, got {} bytes", bytes.len());
}

#[test]
fn table_walker_produces_table_element() {
    let json = include_str!("fixtures/table-simple.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = lexical_pdf::lexical::walker::walk(&state);
    match &elements[0] {
        lexical_pdf::layout::elements::LayoutElement::Table { rows, .. } => {
            assert_eq!(rows.len(), 3); // 1 header + 2 data rows
            assert!(rows[0].is_header);
            assert!(!rows[1].is_header);
            assert_eq!(rows[0].cells.len(), 2); // 2 columns
        }
        other => panic!("Expected Table, got {:?}", other),
    }
}

#[test]
fn table_pagination_produces_boxes() {
    let json = include_str!("fixtures/table-simple.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = lexical_pdf::lexical::walker::walk(&state);
    let config = PdfConfig::default();
    let pages = lexical_pdf::layout::pagination::paginate(&elements, &config);
    assert_eq!(pages.len(), 1);
    // Should have multiple boxes: backgrounds, borders, text
    assert!(pages[0].boxes.len() >= 6, "Expected at least 6 boxes for a 3x2 table, got {}", pages[0].boxes.len());
}
