use lexical_pdf::config::TextStyle;
use lexical_pdf::layout::elements::StyledSpan;
use lexical_pdf::layout::text::wrap_text;

fn default_style() -> TextStyle {
    TextStyle::default()
}

fn span(text: &str) -> StyledSpan {
    StyledSpan { text: text.into(), ..Default::default() }
}

#[test]
fn wrap_short_text_no_break() {
    let spans = vec![span("Hello")];
    let style = default_style();
    let lines = wrap_text(&spans, &style, 500.0);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].runs.len(), 1);
    assert_eq!(lines[0].runs[0].text, "Hello");
}

#[test]
fn wrap_long_text_breaks() {
    let spans = vec![span("The quick brown fox jumps over the lazy dog and keeps going for a while")];
    let style = default_style();
    let lines = wrap_text(&spans, &style, 200.0);
    assert!(lines.len() > 1, "Expected multiple lines, got {}", lines.len());
}

#[test]
fn explicit_newline_creates_new_line() {
    let spans = vec![span("Line one\nLine two")];
    let style = default_style();
    let lines = wrap_text(&spans, &style, 500.0);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].runs[0].text, "Line one");
    assert_eq!(lines[1].runs[0].text, "Line two");
}

#[test]
fn empty_spans_produce_one_line() {
    let spans: Vec<StyledSpan> = vec![];
    let style = default_style();
    let lines = wrap_text(&spans, &style, 500.0);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].runs.is_empty());
}

#[test]
fn multiple_spans_merge_same_style() {
    let spans = vec![span("Hello "), span("world")];
    let style = default_style();
    let lines = wrap_text(&spans, &style, 500.0);
    assert_eq!(lines.len(), 1);
    // Same style should merge into one run
    assert_eq!(lines[0].runs.len(), 1);
    assert_eq!(lines[0].runs[0].text, "Hello world");
}

#[test]
fn different_styles_create_separate_runs() {
    let spans = vec![
        span("Hello "),
        StyledSpan { text: "bold".into(), bold: true, ..Default::default() },
    ];
    let style = default_style();
    let lines = wrap_text(&spans, &style, 500.0);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].runs.len(), 2);
    assert_eq!(lines[0].runs[0].text, "Hello ");
    assert_eq!(lines[0].runs[1].text, "bold");
    assert!(lines[0].runs[1].bold);
}

#[test]
fn line_height_uses_style() {
    let spans = vec![span("Hello")];
    let style = default_style();
    let lines = wrap_text(&spans, &style, 500.0);
    let expected_height = style.font_size * style.line_height;
    assert!((lines[0].height - expected_height).abs() < 0.01);
}

#[test]
fn leading_space_stripped_at_line_start() {
    // After a line break, leading space on the next word should be stripped
    let spans = vec![span("word1 word2 word3 word4 word5 word6 word7 word8 word9 word10")];
    let style = default_style();
    let lines = wrap_text(&spans, &style, 100.0);
    // Check that lines after the first don't start with a space
    for (i, line) in lines.iter().enumerate() {
        if i > 0 && !line.runs.is_empty() {
            assert!(
                !line.runs[0].text.starts_with(' '),
                "Line {} starts with a space: {:?}",
                i, line.runs[0].text
            );
        }
    }
}
