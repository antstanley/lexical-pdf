use lexical_pdf::layout::elements::LayoutElement;
use lexical_pdf::lexical::types::EditorState;
use lexical_pdf::lexical::walker::walk;

#[test]
fn walk_simple_paragraph() {
    let json = include_str!("fixtures/simple-paragraph.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    assert_eq!(elements.len(), 1);
    match &elements[0] {
        LayoutElement::Paragraph { spans, .. } => {
            assert_eq!(spans.len(), 1);
            assert_eq!(spans[0].text, "Hello, world!");
            assert!(!spans[0].bold);
        }
        other => panic!("Expected Paragraph, got {:?}", other),
    }
}

#[test]
fn walk_heading_h1() {
    let json = include_str!("fixtures/heading.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    assert_eq!(elements.len(), 1);
    match &elements[0] {
        LayoutElement::Heading { level, spans, .. } => {
            assert_eq!(*level, 1);
            assert_eq!(spans[0].text, "Main Title");
        }
        other => panic!("Expected Heading, got {:?}", other),
    }
}

#[test]
fn walk_blockquote() {
    let json = include_str!("fixtures/quote.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    assert_eq!(elements.len(), 1);
    match &elements[0] {
        LayoutElement::Blockquote { spans } => {
            assert_eq!(spans[0].text, "To be or not to be.");
            assert!(spans[0].italic); // format: 2
        }
        other => panic!("Expected Blockquote, got {:?}", other),
    }
}

#[test]
fn walk_horizontal_rule() {
    let json = include_str!("fixtures/horizontal-rule.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    assert_eq!(elements.len(), 1);
    assert!(matches!(elements[0], LayoutElement::HorizontalRule));
}

#[test]
fn walk_link() {
    let json = include_str!("fixtures/link.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    assert_eq!(elements.len(), 1);
    match &elements[0] {
        LayoutElement::Paragraph { spans, .. } => {
            assert_eq!(spans.len(), 3);
            assert_eq!(spans[0].text, "Visit ");
            assert!(spans[0].link.is_none());
            assert_eq!(spans[1].text, "Example");
            assert_eq!(spans[1].link.as_deref(), Some("https://example.com"));
            assert_eq!(spans[2].text, " for more.");
            assert!(spans[2].link.is_none());
        }
        other => panic!("Expected Paragraph, got {:?}", other),
    }
}

#[test]
fn walk_formatted_text_bitmask() {
    let json = include_str!("fixtures/formatted-text.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    match &elements[0] {
        LayoutElement::Paragraph { spans, .. } => {
            // "Bold" format: 1
            assert!(spans[0].bold);
            assert!(!spans[0].italic);
            // "italic" format: 2
            assert!(!spans[2].bold);
            assert!(spans[2].italic);
            // "bold+italic+underline" format: 11 = 1+2+8
            assert!(spans[4].bold);
            assert!(spans[4].italic);
            assert!(spans[4].underline);
        }
        other => panic!("Expected Paragraph, got {:?}", other),
    }
}

#[test]
fn walk_linebreak() {
    let json = include_str!("fixtures/linebreak.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    match &elements[0] {
        LayoutElement::Paragraph { spans, .. } => {
            assert_eq!(spans.len(), 3);
            assert_eq!(spans[0].text, "Line one");
            assert_eq!(spans[1].text, "\n");
            assert_eq!(spans[2].text, "Line two");
        }
        other => panic!("Expected Paragraph, got {:?}", other),
    }
}

#[test]
fn walk_code_block() {
    let json = include_str!("fixtures/code-block.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    match &elements[0] {
        LayoutElement::CodeBlock { code, language } => {
            assert_eq!(code, "const x = 42\nconsole.log(x)");
            assert_eq!(language.as_deref(), Some("javascript"));
        }
        other => panic!("Expected CodeBlock, got {:?}", other),
    }
}

#[test]
fn walk_bullet_list() {
    let json = include_str!("fixtures/list-bullet.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    match &elements[0] {
        LayoutElement::List { ordered, items, .. } => {
            assert!(!ordered);
            assert_eq!(items.len(), 2);
            assert_eq!(items[0].spans[0].text, "First item");
            assert_eq!(items[1].spans[0].text, "Second item");
        }
        other => panic!("Expected List, got {:?}", other),
    }
}
