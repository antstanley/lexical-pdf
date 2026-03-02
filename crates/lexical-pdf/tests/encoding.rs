use lexical_pdf::pdf::encoding::{escape_pdf_str, format_f32, to_win_ansi};

// --- to_win_ansi ---

#[test]
fn win_ansi_ascii_passthrough() {
    assert_eq!(to_win_ansi("Hello"), b"Hello");
    assert_eq!(to_win_ansi("ABC 123 !@#"), b"ABC 123 !@#");
}

#[test]
fn win_ansi_smart_quotes() {
    // U+2018/2019 → 0x91/0x92
    assert_eq!(to_win_ansi("\u{2018}"), vec![0x91]);
    assert_eq!(to_win_ansi("\u{2019}"), vec![0x92]);
    // U+201C/201D → 0x93/0x94
    assert_eq!(to_win_ansi("\u{201C}"), vec![0x93]);
    assert_eq!(to_win_ansi("\u{201D}"), vec![0x94]);
}

#[test]
fn win_ansi_dashes_and_special() {
    assert_eq!(to_win_ansi("\u{2013}"), vec![0x96]); // en dash
    assert_eq!(to_win_ansi("\u{2014}"), vec![0x97]); // em dash
    assert_eq!(to_win_ansi("\u{2026}"), vec![0x85]); // ellipsis
    assert_eq!(to_win_ansi("\u{2022}"), vec![0x95]); // bullet
}

#[test]
fn win_ansi_accented_chars() {
    // Latin-1 supplement range maps directly: é = U+00E9 → 0xE9
    assert_eq!(to_win_ansi("é"), vec![0xE9]);
    assert_eq!(to_win_ansi("ü"), vec![0xFC]);
    assert_eq!(to_win_ansi("ñ"), vec![0xF1]);
    assert_eq!(to_win_ansi("café"), vec![b'c', b'a', b'f', 0xE9]);
}

#[test]
fn win_ansi_unmapped_chars_become_question_mark() {
    // CJK character — not in WinAnsi
    assert_eq!(to_win_ansi("\u{4E16}"), vec![b'?']);
    // Emoji — not in WinAnsi
    assert_eq!(to_win_ansi("\u{1F600}"), vec![b'?']);
}

#[test]
fn win_ansi_mixed_content() {
    let result = to_win_ansi("café \u{201C}hello\u{201D}");
    assert_eq!(result, vec![b'c', b'a', b'f', 0xE9, b' ', 0x93, b'h', b'e', b'l', b'l', b'o', 0x94]);
}

// --- escape_pdf_str ---

#[test]
fn escape_pdf_str_plain_text() {
    assert_eq!(escape_pdf_str("hello"), "hello");
}

#[test]
fn escape_pdf_str_parens_and_backslash() {
    assert_eq!(escape_pdf_str("(test)"), "\\(test\\)");
    assert_eq!(escape_pdf_str("back\\slash"), "back\\\\slash");
}

#[test]
fn escape_pdf_str_newlines() {
    assert_eq!(escape_pdf_str("line1\nline2"), "line1\\nline2");
    assert_eq!(escape_pdf_str("cr\rhere"), "cr\\rhere");
}

#[test]
fn escape_pdf_str_combined() {
    assert_eq!(escape_pdf_str("a(b\\c\n)"), "a\\(b\\\\c\\n\\)");
}

// --- format_f32 ---

#[test]
fn format_f32_integers() {
    assert_eq!(format_f32(0.0), "0");
    assert_eq!(format_f32(42.0), "42");
    assert_eq!(format_f32(-7.0), "-7");
    assert_eq!(format_f32(100.0), "100");
}

#[test]
fn format_f32_decimals() {
    assert_eq!(format_f32(3.14), "3.14");
    assert_eq!(format_f32(-0.5), "-0.50");
    assert_eq!(format_f32(27.34), "27.34");
}

#[test]
fn format_f32_avoids_scientific_notation() {
    // Large integers should not use scientific notation
    let result = format_f32(100000.0);
    assert!(!result.contains('e'), "Should avoid scientific notation: {}", result);
    assert_eq!(result, "100000");
}
