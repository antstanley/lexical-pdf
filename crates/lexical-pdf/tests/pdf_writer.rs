use lexical_pdf::pdf::objects::PdfDocument;
use lexical_pdf::pdf::stream::ContentStream;

#[test]
fn write_minimal_pdf() {
    let mut doc = PdfDocument::new();
    doc.add_page(595.28, 841.89); // A4
    let bytes = doc.finish();
    let header = std::str::from_utf8(&bytes[..5]).unwrap();
    assert_eq!(header, "%PDF-");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("xref"));
    assert!(text.contains("%%EOF"));
}

#[test]
fn write_pdf_with_content() {
    let mut doc = PdfDocument::new();
    let font_tag = doc.add_font("Helvetica");
    let page_id = doc.add_page(595.28, 841.89);
    doc.update_page_fonts();

    let mut stream = ContentStream::new();
    stream.begin_text();
    stream.set_font(&font_tag, 12.0);
    stream.move_to(72.0, 769.89);
    stream.show_text(b"Hello, PDF!");
    stream.end_text();

    doc.set_page_contents(page_id, &stream.finish());
    let bytes = doc.finish();

    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("Helvetica"));
    assert!(text.contains("/Type /Font"));
    assert!(text.contains("FlateDecode"));
}

#[test]
fn write_pdf_multiple_pages() {
    let mut doc = PdfDocument::new();
    doc.add_page(595.28, 841.89);
    doc.add_page(595.28, 841.89);
    doc.add_page(595.28, 841.89);
    let bytes = doc.finish();

    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Count 3"));
}
