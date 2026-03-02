use crate::config::HorizontalAlign;

#[derive(Debug, Clone)]
pub enum LayoutElement {
    Heading {
        level: u8,
        spans: Vec<StyledSpan>,
        alignment: HorizontalAlign,
    },
    Paragraph {
        spans: Vec<StyledSpan>,
        alignment: HorizontalAlign,
        indent: u32,
    },
    Blockquote {
        spans: Vec<StyledSpan>,
    },
    List {
        ordered: bool,
        start: u32,
        items: Vec<ListItem>,
    },
    CodeBlock {
        code: String,
        language: Option<String>,
    },
    Table {
        col_widths: Option<Vec<f32>>,
        rows: Vec<TableRow>,
    },
    Image {
        src: String,
        alt: Option<String>,
        caption: Option<String>,
        width: Option<u32>,
        height: Option<u32>,
    },
    HorizontalRule,
    Callout {
        emoji: Option<String>,
        text: Vec<StyledSpan>,
        callout_type: Option<String>,
    },
    Spacer {
        height: f32,
    },
}

#[derive(Debug, Clone)]
pub struct ListItem {
    pub spans: Vec<StyledSpan>,
    pub children: Vec<LayoutElement>,
    pub checked: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct TableRow {
    pub cells: Vec<TableCell>,
    pub is_header: bool,
}

#[derive(Debug, Clone)]
pub struct TableCell {
    pub content: Vec<LayoutElement>,
    pub col_span: u32,
    pub row_span: u32,
    pub background_color: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct StyledSpan {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub code: bool,
    pub superscript: bool,
    pub subscript: bool,
    pub highlight: bool,
    pub link: Option<String>,
}
