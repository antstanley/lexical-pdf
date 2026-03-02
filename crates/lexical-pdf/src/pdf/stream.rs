use std::fmt::Write;

/// Builds PDF content stream operators.
pub struct ContentStream {
    buf: String,
}

impl ContentStream {
    pub fn new() -> Self {
        Self {
            buf: String::new(),
        }
    }

    /// Save graphics state
    pub fn save(&mut self) {
        self.buf.push_str("q\n");
    }

    /// Restore graphics state
    pub fn restore(&mut self) {
        self.buf.push_str("Q\n");
    }

    /// Begin text object
    pub fn begin_text(&mut self) {
        self.buf.push_str("BT\n");
    }

    /// End text object
    pub fn end_text(&mut self) {
        self.buf.push_str("ET\n");
    }

    /// Set font: /F1 12 Tf
    pub fn set_font(&mut self, name: &str, size: f32) {
        write!(self.buf, "/{} {} Tf\n", name, format_f32(size)).unwrap();
    }

    /// Set leading (line spacing): 14 TL
    pub fn set_leading(&mut self, leading: f32) {
        write!(self.buf, "{} TL\n", format_f32(leading)).unwrap();
    }

    /// Move text position: x y Td
    pub fn move_to(&mut self, x: f32, y: f32) {
        write!(self.buf, "{} {} Td\n", format_f32(x), format_f32(y)).unwrap();
    }

    /// Show text: (escaped string) Tj
    pub fn show_text(&mut self, text: &[u8]) {
        self.buf.push('(');
        for &b in text {
            match b {
                b'(' | b')' | b'\\' => {
                    self.buf.push('\\');
                    self.buf.push(b as char);
                }
                _ => self.buf.push(b as char),
            }
        }
        self.buf.push_str(") Tj\n");
    }

    /// Move to next line and show text: (text) '
    pub fn next_line_show_text(&mut self, text: &[u8]) {
        self.buf.push('(');
        for &b in text {
            match b {
                b'(' | b')' | b'\\' => {
                    self.buf.push('\\');
                    self.buf.push(b as char);
                }
                _ => self.buf.push(b as char),
            }
        }
        self.buf.push_str(") '\n");
    }

    /// Draw a filled rectangle
    pub fn rect_fill(&mut self, x: f32, y: f32, w: f32, h: f32) {
        write!(
            self.buf,
            "{} {} {} {} re f\n",
            format_f32(x),
            format_f32(y),
            format_f32(w),
            format_f32(h)
        )
        .unwrap();
    }

    /// Draw a stroked rectangle
    pub fn rect_stroke(&mut self, x: f32, y: f32, w: f32, h: f32) {
        write!(
            self.buf,
            "{} {} {} {} re S\n",
            format_f32(x),
            format_f32(y),
            format_f32(w),
            format_f32(h)
        )
        .unwrap();
    }

    /// Set fill color (RGB)
    pub fn set_fill_color(&mut self, r: f32, g: f32, b: f32) {
        write!(
            self.buf,
            "{} {} {} rg\n",
            format_f32(r),
            format_f32(g),
            format_f32(b)
        )
        .unwrap();
    }

    /// Set stroke color (RGB)
    pub fn set_stroke_color(&mut self, r: f32, g: f32, b: f32) {
        write!(
            self.buf,
            "{} {} {} RG\n",
            format_f32(r),
            format_f32(g),
            format_f32(b)
        )
        .unwrap();
    }

    /// Set line width
    pub fn set_line_width(&mut self, w: f32) {
        write!(self.buf, "{} w\n", format_f32(w)).unwrap();
    }

    /// Draw a line from (x1,y1) to (x2,y2)
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        write!(
            self.buf,
            "{} {} m {} {} l S\n",
            format_f32(x1),
            format_f32(y1),
            format_f32(x2),
            format_f32(y2)
        )
        .unwrap();
    }

    /// Get the raw bytes
    pub fn finish(self) -> Vec<u8> {
        self.buf.into_bytes()
    }
}

/// Format f32 for PDF (avoids scientific notation, reasonable precision).
fn format_f32(v: f32) -> String {
    if v == v.floor() && v.abs() < 1e6 {
        format!("{}", v as i32)
    } else {
        format!("{:.2}", v)
    }
}
