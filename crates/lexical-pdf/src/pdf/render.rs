use crate::config::{FontFamily, PdfConfig};
use crate::layout::pagination::{BoxContent, Page, PositionedBox};
use crate::pdf::encoding::to_win_ansi;
use crate::pdf::fonts::pdf_font_name;
use crate::pdf::objects::PdfDocument;
use crate::pdf::stream::ContentStream;
use std::collections::HashMap;

/// Font registration map: (family, bold, italic) -> font tag (e.g., "F1")
type FontMap = HashMap<(FontFamily, bool, bool), String>;

/// Render paginated pages into PDF bytes.
pub fn render(pages: &[Page], config: &PdfConfig) -> Result<Vec<u8>, String> {
    let mut doc = PdfDocument::new();
    let font_map = register_standard_fonts(&mut doc);
    let total_pages = pages.len();

    for page in pages {
        let page_id = doc.add_page(config.page.width(), config.page.height());
        doc.update_page_fonts();

        let mut stream = ContentStream::new();
        let page_height = config.page.height();
        let page_width = config.page.width();

        for pbox in &page.boxes {
            render_box(&mut stream, pbox, &font_map, page_height);
        }

        // Render header/footer
        render_header_footer(
            &mut stream, config, &font_map, page.number, total_pages,
            page_width, page_height,
        );

        doc.set_page_contents(page_id, &stream.finish());
    }

    // Add document metadata
    if config.title.is_some() || config.author.is_some() {
        doc.set_metadata(config.title.as_deref(), config.author.as_deref());
    }

    Ok(doc.finish())
}

/// Register all standard font variants that might be used.
fn register_standard_fonts(doc: &mut PdfDocument) -> FontMap {
    let mut map = FontMap::new();
    let variants: &[(FontFamily, bool, bool)] = &[
        (FontFamily::Serif, false, false),
        (FontFamily::Serif, true, false),
        (FontFamily::Serif, false, true),
        (FontFamily::Serif, true, true),
        (FontFamily::SansSerif, false, false),
        (FontFamily::SansSerif, true, false),
        (FontFamily::SansSerif, false, true),
        (FontFamily::SansSerif, true, true),
        (FontFamily::Monospace, false, false),
        (FontFamily::Monospace, true, false),
        (FontFamily::Monospace, false, true),
        (FontFamily::Monospace, true, true),
    ];

    for &(family, bold, italic) in variants {
        let name = pdf_font_name(family, bold, italic);
        let tag = doc.add_font(name);
        map.insert((family, bold, italic), tag);
    }

    map
}

/// Render a single positioned box into the content stream.
fn render_box(
    stream: &mut ContentStream,
    pbox: &PositionedBox,
    font_map: &FontMap,
    page_height: f32,
) {
    match &pbox.content {
        BoxContent::TextLines(lines) => {
            // PDF coordinates: origin at bottom-left, y increases upward
            // Our layout coordinates: origin at top-left, y increases downward
            // Convert: pdf_y = page_height - layout_y - baseline_offset
            let mut line_y = pbox.y;

            for line in lines {
                for run in &line.runs {
                    if run.text.is_empty() {
                        continue;
                    }

                    let font_key = (run.font_family, run.bold, run.italic);
                    let font_tag = match font_map.get(&font_key) {
                        Some(tag) => tag,
                        None => continue,
                    };

                    // Baseline: descend from top by roughly 80% of line height
                    // (ascent is roughly font_size * 0.8)
                    let baseline_offset = run.font_size * 0.8;
                    let pdf_x = pbox.x + run.x;
                    let pdf_y = page_height - line_y - baseline_offset;

                    // Set text color
                    let c = &run.color;
                    stream.set_fill_color(c.r, c.g, c.b);

                    stream.begin_text();
                    stream.set_font(font_tag, run.font_size);
                    stream.move_to(pdf_x, pdf_y);
                    stream.show_text(&to_win_ansi(&run.text));
                    stream.end_text();

                    // Underline
                    if run.underline {
                        let underline_y = pdf_y - run.font_size * 0.15;
                        let text_w = crate::pdf::fonts::text_width_pt(
                            &run.text,
                            run.font_family,
                            run.bold,
                            run.italic,
                            run.font_size,
                        );
                        stream.set_stroke_color(c.r, c.g, c.b);
                        stream.set_line_width(run.font_size * 0.05);
                        stream.line(pdf_x, underline_y, pdf_x + text_w, underline_y);
                    }

                    // Strikethrough
                    if run.strikethrough {
                        let strike_y = pdf_y + run.font_size * 0.25;
                        let text_w = crate::pdf::fonts::text_width_pt(
                            &run.text,
                            run.font_family,
                            run.bold,
                            run.italic,
                            run.font_size,
                        );
                        stream.set_stroke_color(c.r, c.g, c.b);
                        stream.set_line_width(run.font_size * 0.05);
                        stream.line(pdf_x, strike_y, pdf_x + text_w, strike_y);
                    }
                }

                line_y += line.height;
            }
        }

        BoxContent::Rect { fill, stroke } => {
            let pdf_y = page_height - pbox.y - pbox.height;
            if let Some(color) = fill {
                stream.set_fill_color(color.r, color.g, color.b);
                stream.rect_fill(pbox.x, pdf_y, pbox.width, pbox.height);
            }
            if let Some((color, width)) = stroke {
                stream.set_stroke_color(color.r, color.g, color.b);
                stream.set_line_width(*width);
                stream.rect_stroke(pbox.x, pdf_y, pbox.width, pbox.height);
            }
        }

        BoxContent::Line { x2, y2, color, width } => {
            let pdf_y1 = page_height - pbox.y;
            let pdf_y2 = page_height - y2;
            stream.set_stroke_color(color.r, color.g, color.b);
            stream.set_line_width(*width);
            stream.line(pbox.x, pdf_y1, *x2, pdf_y2);
        }
    }
}

/// Render header and footer on a page.
fn render_header_footer(
    stream: &mut ContentStream,
    config: &PdfConfig,
    font_map: &FontMap,
    page_num: usize,
    total_pages: usize,
    page_width: f32,
    page_height: f32,
) {
    let font_family = config.style.body.font_family;
    let font_tag = font_map
        .get(&(font_family, false, false))
        .map(|s| s.as_str())
        .unwrap_or("F1");

    // Helper: substitute template variables
    let substitute = |tmpl: &str| -> String {
        tmpl.replace("{page}", &page_num.to_string())
            .replace("{pages}", &total_pages.to_string())
            .replace("{title}", config.title.as_deref().unwrap_or(""))
            .replace("{date}", "") // TODO: add date
    };

    let margin = &config.page.margins;

    // Header
    if let Some(header) = &config.header {
        let hdr_y = margin.top - header.font_size - 4.0; // above content area
        let pdf_y = page_height - hdr_y - header.font_size * 0.8;

        stream.set_fill_color(header.color.r, header.color.g, header.color.b);

        if let Some(left) = &header.left {
            let text = substitute(left);
            stream.begin_text();
            stream.set_font(font_tag, header.font_size);
            stream.move_to(margin.left, pdf_y);
            stream.show_text(&to_win_ansi(&text));
            stream.end_text();
        }
        if let Some(center) = &header.center {
            let text = substitute(center);
            let tw = crate::pdf::fonts::text_width_pt(&text, font_family, false, false, header.font_size);
            let cx = (page_width - tw) / 2.0;
            stream.begin_text();
            stream.set_font(font_tag, header.font_size);
            stream.move_to(cx, pdf_y);
            stream.show_text(&to_win_ansi(&text));
            stream.end_text();
        }
        if let Some(right) = &header.right {
            let text = substitute(right);
            let tw = crate::pdf::fonts::text_width_pt(&text, font_family, false, false, header.font_size);
            let rx = page_width - margin.right - tw;
            stream.begin_text();
            stream.set_font(font_tag, header.font_size);
            stream.move_to(rx, pdf_y);
            stream.show_text(&to_win_ansi(&text));
            stream.end_text();
        }
    }

    // Footer
    if let Some(footer) = &config.footer {
        let ftr_y = page_height - margin.bottom + 4.0; // below content area
        let pdf_y = page_height - ftr_y - footer.font_size * 0.8;

        stream.set_fill_color(footer.color.r, footer.color.g, footer.color.b);

        if let Some(left) = &footer.left {
            let text = substitute(left);
            stream.begin_text();
            stream.set_font(font_tag, footer.font_size);
            stream.move_to(margin.left, pdf_y);
            stream.show_text(&to_win_ansi(&text));
            stream.end_text();
        }
        if let Some(center) = &footer.center {
            let text = substitute(center);
            let tw = crate::pdf::fonts::text_width_pt(&text, font_family, false, false, footer.font_size);
            let cx = (page_width - tw) / 2.0;
            stream.begin_text();
            stream.set_font(font_tag, footer.font_size);
            stream.move_to(cx, pdf_y);
            stream.show_text(&to_win_ansi(&text));
            stream.end_text();
        }
        if let Some(right) = &footer.right {
            let text = substitute(right);
            let tw = crate::pdf::fonts::text_width_pt(&text, font_family, false, false, footer.font_size);
            let rx = page_width - margin.right - tw;
            stream.begin_text();
            stream.set_font(font_tag, footer.font_size);
            stream.move_to(rx, pdf_y);
            stream.show_text(&to_win_ansi(&text));
            stream.end_text();
        }
    }
}
