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

#[test]
fn walk_format_bitmask_combinations() {
    let json = r#"{
        "root": {
            "type": "root", "version": 1, "direction": "ltr",
            "children": [{
                "type": "paragraph", "version": 1,
                "children": [
                    {"type": "text", "version": 1, "text": "bold+italic", "format": 3, "detail": 0, "mode": "normal", "style": ""},
                    {"type": "text", "version": 1, "text": "bold+underline", "format": 9, "detail": 0, "mode": "normal", "style": ""},
                    {"type": "text", "version": 1, "text": "all-flags", "format": 255, "detail": 0, "mode": "normal", "style": ""},
                    {"type": "text", "version": 1, "text": "plain", "format": 0, "detail": 0, "mode": "normal", "style": ""}
                ],
                "direction": "ltr", "format": "", "indent": 0, "textFormat": 0, "textStyle": ""
            }]
        }
    }"#;
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    match &elements[0] {
        LayoutElement::Paragraph { spans, .. } => {
            // format 3 = bold(1) + italic(2)
            assert!(spans[0].bold);
            assert!(spans[0].italic);
            assert!(!spans[0].underline);
            // format 9 = bold(1) + underline(8)
            assert!(spans[1].bold);
            assert!(!spans[1].italic);
            assert!(spans[1].underline);
            // format 255 = all flags set
            assert!(spans[2].bold);
            assert!(spans[2].italic);
            assert!(spans[2].underline);
            assert!(spans[2].strikethrough);
            assert!(spans[2].code);
            assert!(spans[2].subscript);
            assert!(spans[2].superscript);
            assert!(spans[2].highlight);
            // format 0 = plain
            assert!(!spans[3].bold);
            assert!(!spans[3].italic);
            assert!(!spans[3].underline);
        }
        other => panic!("Expected Paragraph, got {:?}", other),
    }
}

#[test]
fn walk_table() {
    let json = include_str!("fixtures/table-simple.json");
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    match &elements[0] {
        LayoutElement::Table { rows, .. } => {
            assert_eq!(rows.len(), 3); // 1 header + 2 data rows
            assert!(rows[0].is_header);
            assert!(!rows[1].is_header);
            assert_eq!(rows[0].cells.len(), 2); // 2 columns
        }
        other => panic!("Expected Table, got {:?}", other),
    }
}

#[test]
fn walk_ordered_list_with_start() {
    let json = r#"{
        "root": {
            "type": "root", "version": 1, "direction": "ltr",
            "children": [{
                "type": "list", "version": 1, "listType": "number", "tag": "ol", "start": 5,
                "children": [
                    {"type": "listitem", "version": 1, "value": 5, "children": [
                        {"type": "text", "version": 1, "text": "Fifth", "format": 0, "detail": 0, "mode": "normal", "style": ""}
                    ], "direction": "ltr", "format": "", "indent": 0},
                    {"type": "listitem", "version": 1, "value": 6, "children": [
                        {"type": "text", "version": 1, "text": "Sixth", "format": 0, "detail": 0, "mode": "normal", "style": ""}
                    ], "direction": "ltr", "format": "", "indent": 0}
                ],
                "direction": "ltr", "format": "", "indent": 0
            }]
        }
    }"#;
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    match &elements[0] {
        LayoutElement::List { ordered, start, items } => {
            assert!(ordered);
            assert_eq!(*start, 5);
            assert_eq!(items.len(), 2);
            assert_eq!(items[0].spans[0].text, "Fifth");
            assert_eq!(items[1].spans[0].text, "Sixth");
        }
        other => panic!("Expected List, got {:?}", other),
    }
}

#[test]
fn walk_nested_list() {
    let json = r#"{
        "root": {
            "type": "root", "version": 1, "direction": "ltr",
            "children": [{
                "type": "list", "version": 1, "listType": "bullet", "tag": "ul", "start": 1,
                "children": [
                    {"type": "listitem", "version": 1, "value": 1, "children": [
                        {"type": "text", "version": 1, "text": "Parent", "format": 0, "detail": 0, "mode": "normal", "style": ""},
                        {"type": "list", "version": 1, "listType": "bullet", "tag": "ul", "start": 1,
                         "children": [
                            {"type": "listitem", "version": 1, "value": 1, "children": [
                                {"type": "text", "version": 1, "text": "Child", "format": 0, "detail": 0, "mode": "normal", "style": ""}
                            ], "direction": "ltr", "format": "", "indent": 1}
                         ],
                         "direction": "ltr", "format": "", "indent": 1}
                    ], "direction": "ltr", "format": "", "indent": 0}
                ],
                "direction": "ltr", "format": "", "indent": 0
            }]
        }
    }"#;
    let state: EditorState = serde_json::from_str(json).unwrap();
    let elements = walk(&state);
    match &elements[0] {
        LayoutElement::List { items, .. } => {
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].spans[0].text, "Parent");
            // Nested list should be in children
            assert_eq!(items[0].children.len(), 1);
            match &items[0].children[0] {
                LayoutElement::List { items: nested, .. } => {
                    assert_eq!(nested[0].spans[0].text, "Child");
                }
                other => panic!("Expected nested List, got {:?}", other),
            }
        }
        other => panic!("Expected List, got {:?}", other),
    }
}
