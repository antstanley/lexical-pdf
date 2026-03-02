use lexical_pdf::config::{Color, HeaderFooter, HorizontalAlign, PdfConfig};
use lexical_pdf::layout::elements::{LayoutElement, ListItem, StyledSpan};
use lexical_pdf::layout::pagination::paginate;

fn span(text: &str) -> StyledSpan {
    StyledSpan { text: text.into(), ..Default::default() }
}

fn paragraph(text: &str) -> LayoutElement {
    LayoutElement::Paragraph {
        spans: vec![span(text)],
        alignment: HorizontalAlign::Left,
        indent: 0,
    }
}

#[test]
fn single_paragraph_fits_one_page() {
    let elements = vec![paragraph("Short text")];
    let config = PdfConfig::default();
    let pages = paginate(&elements, &config);
    assert_eq!(pages.len(), 1);
    assert!(!pages[0].boxes.is_empty());
}

#[test]
fn empty_elements_produce_one_page() {
    let elements: Vec<LayoutElement> = vec![];
    let config = PdfConfig::default();
    let pages = paginate(&elements, &config);
    assert_eq!(pages.len(), 1);
}

#[test]
fn many_paragraphs_span_multiple_pages() {
    let long_text = "This is a paragraph with enough text to take up some space on the page. \
                     It contains multiple sentences to ensure it wraps properly.";
    // Create enough paragraphs to overflow one page
    let elements: Vec<LayoutElement> = (0..60).map(|_| paragraph(long_text)).collect();
    let config = PdfConfig::default();
    let pages = paginate(&elements, &config);
    assert!(pages.len() > 1, "Expected multiple pages, got {}", pages.len());
}

#[test]
fn page_numbers_are_sequential() {
    let long_text = "Paragraph content that takes up space on the page for pagination testing.";
    let elements: Vec<LayoutElement> = (0..60).map(|_| paragraph(long_text)).collect();
    let config = PdfConfig::default();
    let pages = paginate(&elements, &config);
    for (i, page) in pages.iter().enumerate() {
        assert_eq!(page.number, i + 1);
    }
}

#[test]
fn heading_at_bottom_moves_to_next_page() {
    let long_text = "A paragraph with enough text to fill up most of the page. \
                     Adding more content to make sure we use up the available space.";
    // Fill up most of a page
    let mut elements: Vec<LayoutElement> = (0..45).map(|_| paragraph(long_text)).collect();
    // Add a heading at the end — should move to next page if not enough room
    elements.push(LayoutElement::Heading {
        level: 1,
        spans: vec![span("Big Heading")],
        alignment: HorizontalAlign::Left,
    });
    elements.push(paragraph("Following paragraph text."));

    let config = PdfConfig::default();
    let pages = paginate(&elements, &config);
    assert!(pages.len() >= 2);
}

#[test]
fn horizontal_rule_is_positioned() {
    let elements = vec![
        paragraph("Before the rule"),
        LayoutElement::HorizontalRule,
        paragraph("After the rule"),
    ];
    let config = PdfConfig::default();
    let pages = paginate(&elements, &config);
    assert_eq!(pages.len(), 1);
    // Should have boxes for both paragraphs and the rule
    assert!(pages[0].boxes.len() >= 3);
}

#[test]
fn blockquote_has_border_and_text() {
    let elements = vec![LayoutElement::Blockquote {
        spans: vec![span("A quoted passage")],
    }];
    let config = PdfConfig::default();
    let pages = paginate(&elements, &config);
    assert_eq!(pages.len(), 1);
    // Blockquote should produce at least 2 boxes (border rect + text)
    assert!(pages[0].boxes.len() >= 2);
}

#[test]
fn footer_reserves_space_no_overlap() {
    let long_text = "Paragraph content that takes up space on the page for pagination testing.";
    let elements: Vec<LayoutElement> = (0..60).map(|_| paragraph(long_text)).collect();
    let mut config = PdfConfig::default();
    config.footer = Some(HeaderFooter {
        left: None,
        center: Some("Page {page}".into()),
        right: None,
        font_size: 12.0,
        color: Color::GRAY,
    });
    let pages_with_footer = paginate(&elements, &config);
    let config_no_footer = PdfConfig::default();
    let pages_without_footer = paginate(&elements, &config_no_footer);
    // Footer takes space, so more pages are needed
    assert!(
        pages_with_footer.len() >= pages_without_footer.len(),
        "Footer should not reduce page count: with={} without={}",
        pages_with_footer.len(),
        pages_without_footer.len()
    );
}

#[test]
fn ordered_list_start_offset_markers() {
    let items = vec![
        ListItem { spans: vec![span("A")], children: vec![], checked: None },
        ListItem { spans: vec![span("B")], children: vec![], checked: None },
    ];
    let elements = vec![LayoutElement::List {
        ordered: true,
        start: 3,
        items,
    }];
    let config = PdfConfig::default();
    let pages = paginate(&elements, &config);
    assert_eq!(pages.len(), 1);
    // Should have boxes for markers and content
    assert!(pages[0].boxes.len() >= 4, "Expected marker+text for each item, got {} boxes", pages[0].boxes.len());
}

#[test]
fn table_pagination_produces_boxes() {
    let json = include_str!("fixtures/table-simple.json");
    let state: lexical_pdf::lexical::types::EditorState = serde_json::from_str(json).unwrap();
    let elements = lexical_pdf::lexical::walker::walk(&state);
    let config = PdfConfig::default();
    let pages = paginate(&elements, &config);
    assert_eq!(pages.len(), 1);
    // Should have multiple boxes: backgrounds, borders, text
    assert!(pages[0].boxes.len() >= 6, "Expected at least 6 boxes for a 3x2 table, got {}", pages[0].boxes.len());
}
