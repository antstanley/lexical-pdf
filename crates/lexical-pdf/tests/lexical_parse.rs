use lexical_pdf::lexical::types::EditorState;

#[test]
fn parse_simple_paragraph() {
    let json = include_str!("fixtures/simple-paragraph.json");
    let state: EditorState = serde_json::from_str(json).expect("Failed to parse");
    assert_eq!(state.root.node_type, "root");
    assert_eq!(state.root.children.len(), 1);
}

#[test]
fn parse_heading() {
    let json = include_str!("fixtures/heading.json");
    let state: EditorState = serde_json::from_str(json).expect("Failed to parse");
    assert_eq!(state.root.children.len(), 1);
}

#[test]
fn parse_quote() {
    let json = include_str!("fixtures/quote.json");
    let state: EditorState = serde_json::from_str(json).expect("Failed to parse");
    assert_eq!(state.root.children.len(), 1);
}

#[test]
fn parse_horizontal_rule() {
    let json = include_str!("fixtures/horizontal-rule.json");
    let state: EditorState = serde_json::from_str(json).expect("Failed to parse");
    assert_eq!(state.root.children.len(), 1);
}

#[test]
fn parse_link() {
    let json = include_str!("fixtures/link.json");
    let state: EditorState = serde_json::from_str(json).expect("Failed to parse");
    assert_eq!(state.root.children.len(), 1);
}

#[test]
fn parse_formatted_text() {
    let json = include_str!("fixtures/formatted-text.json");
    let state: EditorState = serde_json::from_str(json).expect("Failed to parse");
    assert_eq!(state.root.children.len(), 1);
}

#[test]
fn parse_text_format_bitmask() {
    // format: 3 = bold + italic
    let json = r#"{
        "root": {
            "type": "root", "version": 1, "direction": "ltr",
            "children": [{
                "type": "paragraph", "version": 1,
                "children": [
                    {"type": "text", "version": 1, "text": "bold+italic", "format": 3, "detail": 0, "mode": "normal", "style": ""},
                    {"type": "text", "version": 1, "text": "bold+underline", "format": 9, "detail": 0, "mode": "normal", "style": ""},
                    {"type": "text", "version": 1, "text": "plain", "format": 0, "detail": 0, "mode": "normal", "style": ""}
                ],
                "direction": "ltr", "format": "", "indent": 0, "textFormat": 0, "textStyle": ""
            }]
        }
    }"#;
    let state: EditorState = serde_json::from_str(json).expect("Failed to parse");
    assert_eq!(state.root.children.len(), 1);
}

#[test]
fn parse_linebreak() {
    let json = include_str!("fixtures/linebreak.json");
    let state: EditorState = serde_json::from_str(json).expect("Failed to parse");
    assert_eq!(state.root.children.len(), 1);
}

#[test]
fn parse_code_block() {
    let json = include_str!("fixtures/code-block.json");
    let state: EditorState = serde_json::from_str(json).expect("Failed to parse");
    assert_eq!(state.root.children.len(), 1);
}

#[test]
fn parse_bullet_list() {
    let json = include_str!("fixtures/list-bullet.json");
    let state: EditorState = serde_json::from_str(json).expect("Failed to parse");
    assert_eq!(state.root.children.len(), 1);
}
