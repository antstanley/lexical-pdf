use crate::config::{Color, FontFamily, TextStyle};
use crate::layout::elements::StyledSpan;
use crate::pdf::fonts::text_width_pt;

/// A single line of text, containing one or more runs.
#[derive(Debug, Clone)]
pub struct TextLine {
    pub runs: Vec<TextRun>,
    pub width: f32,
    pub height: f32,
}

/// A contiguous run of text with uniform styling.
#[derive(Debug, Clone)]
pub struct TextRun {
    pub text: String,
    pub x: f32,
    pub font_family: FontFamily,
    pub bold: bool,
    pub italic: bool,
    pub font_size: f32,
    pub color: Color,
    pub underline: bool,
    pub strikethrough: bool,
    pub link: Option<String>,
}

/// Wrap styled spans into lines that fit within `max_width` points.
///
/// The `style` provides the base font family, size, line height, and color.
/// Individual spans may override bold/italic/underline/strikethrough via their flags.
/// Inline code spans use `FontFamily::Monospace`.
pub fn wrap_text(
    spans: &[StyledSpan],
    style: &TextStyle,
    max_width: f32,
) -> Vec<TextLine> {
    let line_height = style.font_size * style.line_height;
    let mut lines: Vec<TextLine> = Vec::new();
    let mut current_runs: Vec<TextRun> = Vec::new();
    let mut current_x: f32 = 0.0;

    for span in spans {
        let font_family = if span.code {
            FontFamily::Monospace
        } else {
            style.font_family
        };
        let bold = span.bold;
        let italic = span.italic;
        let font_size = style.font_size;

        // Split on newlines first, then wrap words within each segment
        let segments: Vec<&str> = span.text.split('\n').collect();

        for (seg_idx, segment) in segments.iter().enumerate() {
            // Explicit newline: flush current line before processing next segment
            if seg_idx > 0 {
                lines.push(TextLine {
                    runs: std::mem::take(&mut current_runs),
                    width: current_x,
                    height: line_height,
                });
                current_x = 0.0;
            }

            if segment.is_empty() {
                continue;
            }

            // Split segment into words (preserving spaces)
            let words = split_words(segment);

            for word in &words {
                let word_width = text_width_pt(word, font_family, bold, italic, font_size);

                // If this word doesn't fit on the current line (and line isn't empty), break
                if current_x > 0.0 && current_x + word_width > max_width {
                    // Flush current line
                    lines.push(TextLine {
                        runs: std::mem::take(&mut current_runs),
                        width: current_x,
                        height: line_height,
                    });
                    current_x = 0.0;
                }

                // If a single word is wider than max_width, force it on its own line
                // (no character-level breaking for now)

                // Strip leading space from word if it's the start of a line
                let text = if current_x == 0.0 && word.starts_with(' ') {
                    word.trim_start()
                } else {
                    word
                };

                if text.is_empty() {
                    continue;
                }

                let actual_width = if text.len() != word.len() {
                    text_width_pt(text, font_family, bold, italic, font_size)
                } else {
                    word_width
                };

                // Try to merge with the last run if same style
                let merged = if let Some(last) = current_runs.last_mut() {
                    if last.font_family == font_family
                        && last.bold == bold
                        && last.italic == italic
                        && last.underline == span.underline
                        && last.strikethrough == span.strikethrough
                        && last.link == span.link
                    {
                        last.text.push_str(text);
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };

                if !merged {
                    current_runs.push(TextRun {
                        text: text.to_string(),
                        x: current_x,
                        font_family,
                        bold,
                        italic,
                        font_size,
                        color: style.color,
                        underline: span.underline,
                        strikethrough: span.strikethrough,
                        link: span.link.clone(),
                    });
                }

                current_x += actual_width;
            }
        }
    }

    // Flush remaining runs
    if !current_runs.is_empty() {
        lines.push(TextLine {
            runs: current_runs,
            width: current_x,
            height: line_height,
        });
    }

    // Ensure at least one line for empty input
    if lines.is_empty() {
        lines.push(TextLine {
            runs: Vec::new(),
            width: 0.0,
            height: line_height,
        });
    }

    lines
}

/// Split text into "words" where each word includes its trailing/leading whitespace.
/// E.g., "hello world" -> ["hello ", "world"]
fn split_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();

    for ch in text.chars() {
        if ch == ' ' || ch == '\t' {
            current.push(' '); // normalize tabs to spaces
            words.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }

    if !current.is_empty() {
        words.push(current);
    }

    words
}
