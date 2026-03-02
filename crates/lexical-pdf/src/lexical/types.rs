use serde::{Deserialize, Serialize};

/// Top-level editor state — the input to the PDF generator.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorState {
    pub root: RootNode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootNode {
    #[serde(rename = "type")]
    pub node_type: String,
    pub version: u32,
    pub children: Vec<BlockNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
    pub indent: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Ltr,
    Rtl,
}

// --- Block Nodes ---

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum BlockNode {
    #[serde(rename = "paragraph")]
    Paragraph(ParagraphNode),
    #[serde(rename = "heading")]
    Heading(HeadingNode),
    #[serde(rename = "quote")]
    Quote(QuoteNode),
    #[serde(rename = "list")]
    List(ListNode),
    #[serde(rename = "code")]
    Code(CodeNode),
    #[serde(rename = "table")]
    Table(TableNode),
    #[serde(rename = "horizontalrule")]
    HorizontalRule(HorizontalRuleNode),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParagraphNode {
    pub version: u32,
    pub children: Vec<InlineNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
    pub indent: Option<u32>,
    #[serde(rename = "textFormat")]
    pub text_format: Option<u32>,
    #[serde(rename = "textStyle")]
    pub text_style: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadingNode {
    pub version: u32,
    pub tag: String,
    pub children: Vec<InlineNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
    pub indent: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteNode {
    pub version: u32,
    pub children: Vec<InlineNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
    pub indent: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListNode {
    pub version: u32,
    #[serde(rename = "listType")]
    pub list_type: String,
    pub tag: String,
    pub start: u32,
    pub children: Vec<ListItemNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
    pub indent: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListItemNode {
    #[serde(rename = "type")]
    pub node_type: String,
    pub version: u32,
    pub value: u32,
    pub checked: Option<bool>,
    pub children: Vec<InlineOrBlockNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
    pub indent: Option<u32>,
}

/// List items can contain either inline nodes or nested block nodes (for nested lists).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InlineOrBlockNode {
    Block(BlockNode),
    Inline(InlineNode),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeNode {
    pub version: u32,
    pub language: Option<String>,
    pub children: Vec<CodeChildNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
    pub indent: Option<u32>,
}

/// Children of a CodeNode — either highlighted text tokens or line breaks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum CodeChildNode {
    #[serde(rename = "code-highlight")]
    CodeHighlight(CodeHighlightNode),
    #[serde(rename = "linebreak")]
    LineBreak(LineBreakNode),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeHighlightNode {
    pub version: u32,
    pub text: String,
    #[serde(rename = "highlightType")]
    pub highlight_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableNode {
    pub version: u32,
    #[serde(rename = "colWidths")]
    pub col_widths: Option<Vec<f32>>,
    pub children: Vec<TableRowNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
    pub indent: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRowNode {
    #[serde(rename = "type")]
    pub node_type: String,
    pub version: u32,
    pub height: Option<f32>,
    pub children: Vec<TableCellNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableCellNode {
    #[serde(rename = "type")]
    pub node_type: String,
    pub version: u32,
    #[serde(rename = "colSpan")]
    pub col_span: Option<u32>,
    #[serde(rename = "rowSpan")]
    pub row_span: Option<u32>,
    #[serde(rename = "headerState")]
    pub header_state: Option<u32>,
    pub width: Option<f32>,
    #[serde(rename = "backgroundColor")]
    pub background_color: Option<String>,
    pub children: Vec<BlockNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HorizontalRuleNode {
    pub version: u32,
}

// --- Inline Nodes ---

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InlineNode {
    #[serde(rename = "text")]
    Text(TextNode),
    #[serde(rename = "link")]
    Link(LinkNode),
    #[serde(rename = "autolink")]
    AutoLink(LinkNode),
    #[serde(rename = "linebreak")]
    LineBreak(LineBreakNode),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextNode {
    pub version: u32,
    pub text: String,
    pub format: u32,
    pub detail: Option<u32>,
    pub mode: Option<String>,
    pub style: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkNode {
    pub version: u32,
    pub url: String,
    pub rel: Option<String>,
    pub target: Option<String>,
    pub title: Option<String>,
    pub children: Vec<InlineNode>,
    pub direction: Option<Direction>,
    pub format: Option<String>,
    pub indent: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineBreakNode {
    pub version: u32,
}
