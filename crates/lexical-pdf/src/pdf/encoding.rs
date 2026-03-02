use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::io::Write;

/// Compress bytes with zlib (FlateDecode).
pub fn compress(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

/// Encode a Rust string to WinAnsi bytes. Characters outside WinAnsi are replaced with '?'.
pub fn to_win_ansi(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| {
            let cp = c as u32;
            if cp < 128 {
                cp as u8
            } else {
                match cp {
                    0x2018 => 0x91, // left single quote
                    0x2019 => 0x92, // right single quote
                    0x201C => 0x93, // left double quote
                    0x201D => 0x94, // right double quote
                    0x2013 => 0x96, // en dash
                    0x2014 => 0x97, // em dash
                    0x2026 => 0x85, // ellipsis
                    0x2022 => 0x95, // bullet
                    0x2122 => 0x99, // trademark
                    0x0152 => 0x8C, // OE ligature
                    0x0153 => 0x9C, // oe ligature
                    0x0160 => 0x8A, // S caron
                    0x0161 => 0x9A, // s caron
                    0x0178 => 0x9F, // Y diaeresis
                    0x017D => 0x8E, // Z caron
                    0x017E => 0x9E, // z caron
                    0x0192 => 0x83, // f with hook
                    0x02C6 => 0x88, // circumflex
                    0x02DC => 0x98, // tilde
                    0x2020 => 0x86, // dagger
                    0x2021 => 0x87, // double dagger
                    0x2030 => 0x89, // per mille
                    0x2039 => 0x8B, // single left angle quote
                    0x203A => 0x9B, // single right angle quote
                    // Latin-1 supplement (U+00A0–U+00FF) maps directly
                    0x00A0..=0x00FF => cp as u8,
                    _ => b'?',
                }
            }
        })
        .collect()
}

/// Format f32 for PDF output (avoids scientific notation, reasonable precision).
pub fn format_f32(v: f32) -> String {
    if v == v.floor() && v.abs() < 1e6 {
        format!("{}", v as i32)
    } else {
        format!("{:.2}", v)
    }
}

/// Escape a string for use in a PDF literal string `(...)`.
/// Handles parens, backslashes, newlines, and carriage returns.
pub fn escape_pdf_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out
}
