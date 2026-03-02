use lexical_pdf::config::FontFamily;
use lexical_pdf::pdf::fonts::{char_width, pdf_font_name, text_width, text_width_pt};

#[test]
fn helvetica_space_width() {
    assert_eq!(char_width(FontFamily::SansSerif, false, false, b' '), 278);
}

#[test]
fn helvetica_a_width() {
    assert_eq!(char_width(FontFamily::SansSerif, false, false, b'A'), 667);
}

#[test]
fn helvetica_apostrophe_width() {
    assert_eq!(char_width(FontFamily::SansSerif, false, false, b'\''), 191);
}

#[test]
fn courier_is_monospace() {
    // All printable Courier chars should be 600
    for byte in 32..=126u8 {
        assert_eq!(
            char_width(FontFamily::Monospace, false, false, byte),
            600,
            "Courier char {} should be 600",
            byte as char
        );
    }
}

#[test]
fn text_width_hello() {
    // "Hello" in Helvetica: H=722, e=556, l=222, l=222, o=556 = 2278
    let w = text_width("Hello", FontFamily::SansSerif, false, false);
    assert_eq!(w, 2278);
}

#[test]
fn text_width_pt_at_12() {
    let w = text_width_pt("Hello", FontFamily::SansSerif, false, false, 12.0);
    let expected = 2278.0 * 12.0 / 1000.0; // 27.336
    assert!((w - expected).abs() < 0.01);
}

#[test]
fn pdf_font_names() {
    assert_eq!(pdf_font_name(FontFamily::SansSerif, false, false), "Helvetica");
    assert_eq!(pdf_font_name(FontFamily::SansSerif, true, false), "Helvetica-Bold");
    assert_eq!(pdf_font_name(FontFamily::Serif, false, false), "Times-Roman");
    assert_eq!(pdf_font_name(FontFamily::Monospace, false, false), "Courier");
}

#[test]
fn times_roman_widths() {
    assert_eq!(char_width(FontFamily::Serif, false, false, b' '), 250);
    assert_eq!(char_width(FontFamily::Serif, false, false, b'A'), 722);
}

#[test]
fn bold_widths_differ() {
    // Bold 'a' should be different from regular 'a' for Helvetica
    let regular = char_width(FontFamily::SansSerif, false, false, b'a');
    let bold = char_width(FontFamily::SansSerif, true, false, b'a');
    assert_eq!(regular, 556);
    assert_eq!(bold, 556); // Same for lowercase 'a' actually
    // But 'A' differs
    let reg_a = char_width(FontFamily::SansSerif, false, false, b'A');
    let bold_a = char_width(FontFamily::SansSerif, true, false, b'A');
    assert_eq!(reg_a, 667);
    assert_eq!(bold_a, 722);
}
