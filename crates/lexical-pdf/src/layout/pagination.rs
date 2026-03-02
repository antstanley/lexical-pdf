use crate::config::{Color, PdfConfig, TextStyle};
use crate::layout::elements::{LayoutElement, StyledSpan};
use crate::layout::text::{wrap_text, TextLine};

/// A page of positioned boxes.
#[derive(Debug, Clone)]
pub struct Page {
    pub number: usize,
    pub boxes: Vec<PositionedBox>,
}

/// A box positioned at absolute coordinates on a page.
#[derive(Debug, Clone)]
pub struct PositionedBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub content: BoxContent,
}

/// Content types that can be rendered in a positioned box.
#[derive(Debug, Clone)]
pub enum BoxContent {
    TextLines(Vec<TextLine>),
    Rect {
        fill: Option<Color>,
        stroke: Option<(Color, f32)>,
    },
    Line {
        x2: f32,
        y2: f32,
        color: Color,
        width: f32,
    },
}

/// Paginate layout elements into pages with positioned boxes.
pub fn paginate(elements: &[LayoutElement], config: &PdfConfig) -> Vec<Page> {
    let content_width = config.page.content_width();
    // Reserve space for header/footer based on actual font size
    let header_reserve = config.header.as_ref()
        .map(|h| h.font_size * 1.5 + 4.0)
        .unwrap_or(0.0);
    let footer_reserve = config.footer.as_ref()
        .map(|f| f.font_size * 1.5 + 4.0)
        .unwrap_or(0.0);
    let content_height = config.page.content_height() - header_reserve - footer_reserve;
    let margin_left = config.page.margins.left;
    let margin_top = config.page.margins.top + header_reserve;

    let mut pages: Vec<Page> = Vec::new();
    let mut current_boxes: Vec<PositionedBox> = Vec::new();
    let mut cursor_y: f32 = 0.0;
    let mut page_number: usize = 1;

    let mut i = 0;
    while i < elements.len() {
        let element = &elements[i];
        let measured = measure_element(element, config, content_width);

        let total_height = measured.margin_top + measured.body_height + measured.margin_bottom;

        // Check if this element fits on the current page
        if cursor_y > 0.0 && cursor_y + measured.margin_top + measured.body_height > content_height {
            pages.push(Page {
                number: page_number,
                boxes: std::mem::take(&mut current_boxes),
            });
            page_number += 1;
            cursor_y = 0.0;
        }

        // Heading orphan rule
        if matches!(element, LayoutElement::Heading { .. }) {
            let style = style_for_element(element, config);
            let min_following = style.font_size * style.line_height * 2.0;
            let space_after = content_height - (cursor_y + total_height);
            if cursor_y > 0.0 && space_after < min_following {
                pages.push(Page {
                    number: page_number,
                    boxes: std::mem::take(&mut current_boxes),
                });
                page_number += 1;
                cursor_y = 0.0;
            }
        }

        cursor_y += measured.margin_top;

        let abs_x = margin_left;
        let abs_y = margin_top + cursor_y;

        emit_boxes(element, config, abs_x, abs_y, content_width, &measured, &mut current_boxes);

        cursor_y += measured.body_height + measured.margin_bottom;
        i += 1;
    }

    // Flush final page
    if !current_boxes.is_empty() || pages.is_empty() {
        pages.push(Page {
            number: page_number,
            boxes: current_boxes,
        });
    }

    pages
}

struct MeasuredElement {
    margin_top: f32,
    margin_bottom: f32,
    body_height: f32,
    lines: Vec<TextLine>,
    table_data: Option<TableMeasured>,
}

struct TableMeasured {
    col_widths: Vec<f32>,
    row_heights: Vec<f32>,
    cell_lines: Vec<Vec<Vec<TextLine>>>,
    is_header: Vec<bool>,
}

fn style_for_element<'a>(element: &LayoutElement, config: &'a PdfConfig) -> &'a TextStyle {
    match element {
        LayoutElement::Heading { level, .. } => match level {
            1 => &config.style.h1,
            2 => &config.style.h2,
            3 => &config.style.h3,
            4 => &config.style.h4,
            5 => &config.style.h5,
            _ => &config.style.h6,
        },
        LayoutElement::Paragraph { .. } => &config.style.body,
        LayoutElement::Blockquote { .. } => &config.style.blockquote.text,
        LayoutElement::CodeBlock { .. } => &config.style.code_block.text,
        LayoutElement::List { .. } => &config.style.list.text,
        _ => &config.style.body,
    }
}

fn measure_element(
    element: &LayoutElement,
    config: &PdfConfig,
    content_width: f32,
) -> MeasuredElement {
    match element {
        LayoutElement::Heading { spans, level, .. } => {
            let style = match level {
                1 => &config.style.h1,
                2 => &config.style.h2,
                3 => &config.style.h3,
                4 => &config.style.h4,
                5 => &config.style.h5,
                _ => &config.style.h6,
            };
            let lines = wrap_text(spans, style, content_width);
            let body_height: f32 = lines.iter().map(|l| l.height).sum();
            MeasuredElement { margin_top: style.margin_top, margin_bottom: style.margin_bottom, body_height, lines, table_data: None }
        }

        LayoutElement::Paragraph { spans, indent, .. } => {
            let style = &config.style.body;
            let indent_pt = *indent as f32 * config.style.list.indent;
            let avail = content_width - indent_pt;
            let lines = wrap_text(spans, style, avail);
            let body_height: f32 = lines.iter().map(|l| l.height).sum();
            MeasuredElement { margin_top: style.margin_top, margin_bottom: style.margin_bottom, body_height, lines, table_data: None }
        }

        LayoutElement::Blockquote { spans } => {
            let style = &config.style.blockquote.text;
            let avail = content_width - config.style.blockquote.padding_left - config.style.blockquote.border_left_width;
            let lines = wrap_text(spans, style, avail);
            let body_height: f32 = lines.iter().map(|l| l.height).sum();
            MeasuredElement { margin_top: style.margin_top, margin_bottom: style.margin_bottom, body_height, lines, table_data: None }
        }

        LayoutElement::CodeBlock { code, .. } => {
            let style = &config.style.code_block.text;
            let padding = &config.style.code_block.padding;
            let line_height = style.font_size * style.line_height;
            let code_lines: Vec<&str> = code.split('\n').collect();
            let lines: Vec<TextLine> = code_lines
                .iter()
                .map(|line| {
                    let spans = vec![StyledSpan { text: line.to_string(), code: true, ..Default::default() }];
                    let mut wrapped = wrap_text(&spans, style, f32::MAX);
                    wrapped.pop().unwrap_or(TextLine { runs: Vec::new(), width: 0.0, height: line_height })
                })
                .collect();
            let body_height = padding.top + lines.iter().map(|l| l.height).sum::<f32>() + padding.bottom;
            MeasuredElement { margin_top: style.margin_top, margin_bottom: style.margin_bottom, body_height, lines, table_data: None }
        }

        LayoutElement::List { items, .. } => {
            let style = &config.style.list.text;
            let indent = config.style.list.indent;
            let item_spacing = config.style.list.item_spacing;
            let avail = content_width - indent;
            let mut total_height: f32 = 0.0;
            let mut all_lines: Vec<TextLine> = Vec::new();
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    total_height += item_spacing;
                }
                let lines = wrap_text(&item.spans, style, avail);
                total_height += lines.iter().map(|l| l.height).sum::<f32>();
                all_lines.extend(lines);
            }
            MeasuredElement { margin_top: style.margin_top, margin_bottom: style.margin_bottom, body_height: total_height, lines: all_lines, table_data: None }
        }

        LayoutElement::Table { rows, col_widths } => {
            measure_table(rows, col_widths.as_deref(), config, content_width)
        }

        LayoutElement::HorizontalRule => {
            let hr = &config.style.hr;
            MeasuredElement { margin_top: hr.margin_vertical, margin_bottom: hr.margin_vertical, body_height: hr.thickness, lines: Vec::new(), table_data: None }
        }

        LayoutElement::Spacer { height } => {
            MeasuredElement { margin_top: 0.0, margin_bottom: 0.0, body_height: *height, lines: Vec::new(), table_data: None }
        }

        // Image, Callout — stub
        _ => MeasuredElement { margin_top: 0.0, margin_bottom: 8.0, body_height: 0.0, lines: Vec::new(), table_data: None },
    }
}

fn measure_table(
    rows: &[crate::layout::elements::TableRow],
    col_widths_opt: Option<&[f32]>,
    config: &PdfConfig,
    content_width: f32,
) -> MeasuredElement {
    let table_style = &config.style.table;
    let padding = &table_style.cell_padding;
    let border_w = table_style.border_width;

    // Determine number of columns
    let num_cols = rows.first().map(|r| r.cells.len()).unwrap_or(0);
    if num_cols == 0 {
        return MeasuredElement { margin_top: 8.0, margin_bottom: 8.0, body_height: 0.0, lines: Vec::new(), table_data: None };
    }

    // Calculate column widths
    let col_widths: Vec<f32> = if let Some(cw) = col_widths_opt {
        // Normalize to fit content_width
        let total: f32 = cw.iter().sum();
        if total > 0.0 {
            cw.iter().map(|w| w / total * content_width).collect()
        } else {
            vec![content_width / num_cols as f32; num_cols]
        }
    } else {
        vec![content_width / num_cols as f32; num_cols]
    };

    // Measure each cell
    let mut row_heights: Vec<f32> = Vec::new();
    let mut cell_lines: Vec<Vec<Vec<TextLine>>> = Vec::new();
    let mut is_header: Vec<bool> = Vec::new();

    for row in rows {
        is_header.push(row.is_header);
        let text_style = if row.is_header {
            &table_style.header_text
        } else {
            &table_style.cell_text
        };

        let mut row_cell_lines: Vec<Vec<TextLine>> = Vec::new();
        let mut max_cell_height: f32 = 0.0;

        for (col_idx, cell) in row.cells.iter().enumerate() {
            let cell_width = col_widths.get(col_idx).copied().unwrap_or(100.0);
            let avail = cell_width - padding.left - padding.right - border_w;

            // Flatten cell content into spans
            let spans = flatten_cell_content(&cell.content);
            let lines = wrap_text(&spans, text_style, avail.max(10.0));
            let text_height: f32 = lines.iter().map(|l| l.height).sum();
            let cell_height = padding.top + text_height + padding.bottom;
            if cell_height > max_cell_height {
                max_cell_height = cell_height;
            }
            row_cell_lines.push(lines);
        }

        row_heights.push(max_cell_height);
        cell_lines.push(row_cell_lines);
    }

    let total_height: f32 = row_heights.iter().sum::<f32>() + border_w;

    MeasuredElement {
        margin_top: 8.0,
        margin_bottom: 8.0,
        body_height: total_height,
        lines: Vec::new(),
        table_data: Some(TableMeasured {
            col_widths,
            row_heights,
            cell_lines,
            is_header,
        }),
    }
}

/// Extract spans from cell content (which is a vec of LayoutElements).
fn flatten_cell_content(content: &[LayoutElement]) -> Vec<StyledSpan> {
    let mut spans = Vec::new();
    for elem in content {
        match elem {
            LayoutElement::Paragraph { spans: s, .. } | LayoutElement::Heading { spans: s, .. } => {
                spans.extend(s.iter().cloned());
            }
            _ => {}
        }
    }
    if spans.is_empty() {
        spans.push(StyledSpan::default());
    }
    spans
}

fn emit_boxes(
    element: &LayoutElement,
    config: &PdfConfig,
    x: f32,
    y: f32,
    content_width: f32,
    measured: &MeasuredElement,
    boxes: &mut Vec<PositionedBox>,
) {
    match element {
        LayoutElement::Heading { .. } | LayoutElement::Paragraph { indent: 0, .. } => {
            if !measured.lines.is_empty() {
                boxes.push(PositionedBox {
                    x, y, width: content_width, height: measured.body_height,
                    content: BoxContent::TextLines(measured.lines.clone()),
                });
            }
        }

        LayoutElement::Paragraph { indent, .. } if *indent > 0 => {
            let indent_pt = *indent as f32 * config.style.list.indent;
            if !measured.lines.is_empty() {
                boxes.push(PositionedBox {
                    x: x + indent_pt, y, width: content_width - indent_pt, height: measured.body_height,
                    content: BoxContent::TextLines(measured.lines.clone()),
                });
            }
        }

        LayoutElement::Blockquote { .. } => {
            let bq = &config.style.blockquote;
            boxes.push(PositionedBox {
                x, y, width: bq.border_left_width, height: measured.body_height,
                content: BoxContent::Rect { fill: Some(bq.border_left_color), stroke: None },
            });
            if !measured.lines.is_empty() {
                boxes.push(PositionedBox {
                    x: x + bq.border_left_width + bq.padding_left, y,
                    width: content_width - bq.border_left_width - bq.padding_left,
                    height: measured.body_height,
                    content: BoxContent::TextLines(measured.lines.clone()),
                });
            }
        }

        LayoutElement::CodeBlock { .. } => {
            let cb = &config.style.code_block;
            boxes.push(PositionedBox {
                x, y, width: content_width, height: measured.body_height,
                content: BoxContent::Rect { fill: Some(cb.background_color), stroke: None },
            });
            if !measured.lines.is_empty() {
                let text_height = measured.lines.iter().map(|l| l.height).sum::<f32>();
                boxes.push(PositionedBox {
                    x: x + cb.padding.left, y: y + cb.padding.top,
                    width: content_width - cb.padding.left - cb.padding.right,
                    height: text_height,
                    content: BoxContent::TextLines(measured.lines.clone()),
                });
            }
        }

        LayoutElement::List { items, ordered, start } => {
            let style = &config.style.list;
            let indent = style.indent;
            let mut item_y = y;

            for (idx, item) in items.iter().enumerate() {
                let marker = if *ordered { format!("{}.", *start as usize + idx) } else { style.bullet_char.clone() };
                let marker_spans = vec![StyledSpan { text: marker, ..Default::default() }];
                let marker_lines = wrap_text(&marker_spans, &style.text, indent);
                let line_height = style.text.font_size * style.text.line_height;
                boxes.push(PositionedBox {
                    x, y: item_y, width: indent, height: line_height,
                    content: BoxContent::TextLines(marker_lines),
                });

                let avail = content_width - indent;
                let item_lines = wrap_text(&item.spans, &style.text, avail);
                let item_height: f32 = item_lines.iter().map(|l| l.height).sum();
                if !item_lines.is_empty() {
                    boxes.push(PositionedBox {
                        x: x + indent, y: item_y, width: avail, height: item_height,
                        content: BoxContent::TextLines(item_lines),
                    });
                }

                item_y += item_height + style.item_spacing;
            }
        }

        LayoutElement::Table { .. } => {
            if let Some(td) = &measured.table_data {
                emit_table_boxes(x, y, config, td, boxes);
            }
        }

        LayoutElement::HorizontalRule => {
            let hr = &config.style.hr;
            let rule_width = content_width * hr.width_ratio;
            let rule_x = x + (content_width - rule_width) / 2.0;
            boxes.push(PositionedBox {
                x: rule_x, y, width: rule_width, height: hr.thickness,
                content: BoxContent::Line { x2: rule_x + rule_width, y2: y, color: hr.color, width: hr.thickness },
            });
        }

        _ => {}
    }
}

fn emit_table_boxes(
    x: f32,
    y: f32,
    config: &PdfConfig,
    td: &TableMeasured,
    boxes: &mut Vec<PositionedBox>,
) {
    let ts = &config.style.table;
    let padding = &ts.cell_padding;
    let border_w = ts.border_width;
    let border_color = ts.border_color;

    let mut row_y = y;

    for (row_idx, row_height) in td.row_heights.iter().enumerate() {
        let is_hdr = td.is_header.get(row_idx).copied().unwrap_or(false);
        let mut cell_x = x;

        // Row background
        if is_hdr {
            let total_width: f32 = td.col_widths.iter().sum();
            boxes.push(PositionedBox {
                x: cell_x, y: row_y, width: total_width, height: *row_height,
                content: BoxContent::Rect { fill: Some(ts.header_background), stroke: None },
            });
        } else if let Some(stripe) = ts.stripe_color {
            if row_idx % 2 == 0 {
                let total_width: f32 = td.col_widths.iter().sum();
                boxes.push(PositionedBox {
                    x: cell_x, y: row_y, width: total_width, height: *row_height,
                    content: BoxContent::Rect { fill: Some(stripe), stroke: None },
                });
            }
        }

        // Cell borders and content
        for (col_idx, col_width) in td.col_widths.iter().enumerate() {
            // Cell border
            boxes.push(PositionedBox {
                x: cell_x, y: row_y, width: *col_width, height: *row_height,
                content: BoxContent::Rect { fill: None, stroke: Some((border_color, border_w)) },
            });

            // Cell text
            if let Some(row_cells) = td.cell_lines.get(row_idx) {
                if let Some(lines) = row_cells.get(col_idx) {
                    if !lines.is_empty() {
                        let text_height: f32 = lines.iter().map(|l| l.height).sum();
                        boxes.push(PositionedBox {
                            x: cell_x + padding.left,
                            y: row_y + padding.top,
                            width: col_width - padding.left - padding.right,
                            height: text_height,
                            content: BoxContent::TextLines(lines.clone()),
                        });
                    }
                }
            }

            cell_x += col_width;
        }

        row_y += row_height;
    }
}
