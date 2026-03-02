use crate::config::HorizontalAlign;
use crate::layout::elements::*;
use crate::lexical::types::*;

pub fn walk(state: &EditorState) -> Vec<LayoutElement> {
    let mut elements = Vec::new();
    for block in &state.root.children {
        walk_block(block, &mut elements);
    }
    elements
}

fn walk_block(block: &BlockNode, out: &mut Vec<LayoutElement>) {
    match block {
        BlockNode::Paragraph(p) => {
            let spans = walk_inlines(&p.children);
            let alignment = parse_alignment(p.format.as_deref());
            out.push(LayoutElement::Paragraph {
                spans,
                alignment,
                indent: p.indent.unwrap_or(0),
            });
        }
        BlockNode::Heading(h) => {
            let spans = walk_inlines(&h.children);
            let level = parse_heading_level(&h.tag);
            let alignment = parse_alignment(h.format.as_deref());
            out.push(LayoutElement::Heading {
                level,
                spans,
                alignment,
            });
        }
        BlockNode::Quote(q) => {
            let spans = walk_inlines(&q.children);
            out.push(LayoutElement::Blockquote { spans });
        }
        BlockNode::HorizontalRule(_) => {
            out.push(LayoutElement::HorizontalRule);
        }
        BlockNode::List(list) => {
            let ordered = list.list_type == "number";
            let items = walk_list_items(&list.children, &list.list_type);
            out.push(LayoutElement::List { ordered, start: list.start, items });
        }
        BlockNode::Code(code) => {
            let mut text = String::new();
            for child in &code.children {
                match child {
                    CodeChildNode::CodeHighlight(ch) => text.push_str(&ch.text),
                    CodeChildNode::LineBreak(_) => text.push('\n'),
                }
            }
            out.push(LayoutElement::CodeBlock {
                code: text,
                language: code.language.clone(),
            });
        }
        BlockNode::Table(table) => {
            let rows = table
                .children
                .iter()
                .map(|row| {
                    let cells = row
                        .children
                        .iter()
                        .map(|cell| {
                            let mut content = Vec::new();
                            for block in &cell.children {
                                walk_block(block, &mut content);
                            }
                            TableCell {
                                content,
                                col_span: cell.col_span.unwrap_or(1),
                                row_span: cell.row_span.unwrap_or(1),
                                background_color: cell.background_color.clone(),
                            }
                        })
                        .collect::<Vec<_>>();
                    let is_header = row
                        .children
                        .first()
                        .and_then(|c| c.header_state)
                        .map(|h| h & 1 != 0)
                        .unwrap_or(false);
                    TableRow { cells, is_header }
                })
                .collect();
            out.push(LayoutElement::Table {
                col_widths: table.col_widths.clone(),
                rows,
            });
        }
    }
}

fn walk_list_items(items: &[ListItemNode], list_type: &str) -> Vec<ListItem> {
    items
        .iter()
        .map(|item| {
            let mut spans = Vec::new();
            let mut children = Vec::new();

            for child in &item.children {
                match child {
                    InlineOrBlockNode::Inline(inline) => {
                        walk_inline(inline, &mut spans);
                    }
                    InlineOrBlockNode::Block(block) => {
                        walk_block(block, &mut children);
                    }
                }
            }

            ListItem {
                spans,
                children,
                checked: if list_type == "check" {
                    Some(item.checked.unwrap_or(false))
                } else {
                    None
                },
            }
        })
        .collect()
}

fn walk_inlines(nodes: &[InlineNode]) -> Vec<StyledSpan> {
    let mut spans = Vec::new();
    for node in nodes {
        walk_inline(node, &mut spans);
    }
    spans
}

fn walk_inline(node: &InlineNode, spans: &mut Vec<StyledSpan>) {
    match node {
        InlineNode::Text(t) => {
            spans.push(StyledSpan {
                text: t.text.clone(),
                bold: t.format & 1 != 0,
                italic: t.format & 2 != 0,
                strikethrough: t.format & 4 != 0,
                underline: t.format & 8 != 0,
                code: t.format & 16 != 0,
                subscript: t.format & 32 != 0,
                superscript: t.format & 64 != 0,
                highlight: t.format & 128 != 0,
                link: None,
            });
        }
        InlineNode::Link(l) | InlineNode::AutoLink(l) => {
            let inner = walk_inlines(&l.children);
            for mut span in inner {
                span.link = Some(l.url.clone());
                spans.push(span);
            }
        }
        InlineNode::LineBreak(_) => {
            spans.push(StyledSpan {
                text: "\n".to_string(),
                ..StyledSpan::default()
            });
        }
    }
}

fn parse_heading_level(tag: &str) -> u8 {
    match tag {
        "h1" => 1,
        "h2" => 2,
        "h3" => 3,
        "h4" => 4,
        "h5" => 5,
        "h6" => 6,
        _ => 1,
    }
}

fn parse_alignment(format: Option<&str>) -> HorizontalAlign {
    match format {
        Some("center") => HorizontalAlign::Center,
        Some("right") => HorizontalAlign::Right,
        _ => HorizontalAlign::Left,
    }
}
