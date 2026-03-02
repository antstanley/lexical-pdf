use super::encoding::{compress, escape_pdf_str, format_f32};
use std::io::Write;

/// A PDF document builder. Tracks objects, assigns IDs, writes the final byte stream.
pub struct PdfDocument {
    objects: Vec<PdfObject>,
    next_id: u32,
    catalog_id: u32,
    pages_id: u32,
    /// Structured page metadata — emitted at finish() time.
    pages: Vec<PageInfo>,
    /// Map of font tag (e.g., "F1") to font object ID.
    font_entries: Vec<(String, u32)>,
    /// Document metadata.
    info_title: Option<String>,
    info_author: Option<String>,
}

struct PageInfo {
    page_id: u32,
    width: f32,
    height: f32,
    content_stream_id: Option<u32>,
}

struct PdfObject {
    id: u32,
    data: Vec<u8>,
}

impl PdfDocument {
    pub fn new() -> Self {
        let mut doc = PdfDocument {
            objects: Vec::new(),
            next_id: 1,
            catalog_id: 0,
            pages_id: 0,
            pages: Vec::new(),
            font_entries: Vec::new(),
            info_title: None,
            info_author: None,
        };
        // Reserve IDs for catalog and pages
        doc.catalog_id = doc.alloc_id();
        doc.pages_id = doc.alloc_id();
        doc
    }

    /// Allocate the next object ID.
    pub fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Add a raw object.
    pub fn add_object(&mut self, id: u32, data: Vec<u8>) {
        self.objects.push(PdfObject { id, data });
    }

    /// Add a page with given dimensions (in points). Returns the page object ID.
    /// The page object is NOT emitted yet — it's built at finish() time.
    pub fn add_page(&mut self, width: f32, height: f32) -> u32 {
        let page_id = self.alloc_id();
        self.pages.push(PageInfo {
            page_id,
            width,
            height,
            content_stream_id: None,
        });
        page_id
    }

    /// Set a content stream on a page. Compresses with FlateDecode.
    pub fn set_page_contents(&mut self, page_id: u32, content: &[u8]) {
        let compressed = compress(content);
        let stream_id = self.alloc_id();

        let mut data = Vec::new();
        write!(
            &mut data,
            "<< /Length {} /Filter /FlateDecode >>\nstream\n",
            compressed.len()
        )
        .unwrap();
        data.extend_from_slice(&compressed);
        data.extend_from_slice(b"\nendstream");

        self.add_object(stream_id, data);

        // Store the content stream reference on the page
        if let Some(page) = self.pages.iter_mut().find(|p| p.page_id == page_id) {
            page.content_stream_id = Some(stream_id);
        }
    }

    /// Add a font resource. Returns the font reference name (e.g., "F1").
    pub fn add_font(&mut self, pdf_name: &str) -> String {
        let tag = format!("F{}", self.font_entries.len() + 1);
        let font_id = self.alloc_id();

        let data = format!(
            "<< /Type /Font /Subtype /Type1 /BaseFont /{} /Encoding /WinAnsiEncoding >>",
            pdf_name
        );
        self.add_object(font_id, data.into_bytes());
        self.font_entries.push((tag.clone(), font_id));

        tag
    }

    /// Build the font resource dictionary fragment.
    fn font_resource_dict(&self) -> String {
        self.font_entries
            .iter()
            .map(|(tag, id)| format!("/{} {} 0 R", tag, id))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Set document metadata (title, author).
    pub fn set_metadata(&mut self, title: Option<&str>, author: Option<&str>) {
        self.info_title = title.map(|s| s.to_string());
        self.info_author = author.map(|s| s.to_string());
    }

    /// Finalize: emit page objects, catalog, xref, trailer. Returns PDF bytes.
    pub fn finish(mut self) -> Vec<u8> {
        let font_dict = self.font_resource_dict();

        // Collect page data before mutating self
        let page_objects: Vec<(u32, Vec<u8>)> = self.pages.iter().map(|page| {
            let contents_ref = match page.content_stream_id {
                Some(id) => format!(" /Contents {} 0 R", id),
                None => String::new(),
            };
            let data = format!(
                "<< /Type /Page /Parent {} 0 R /MediaBox [0 0 {} {}] /Resources << /Font << {} >> >>{} >>",
                self.pages_id,
                format_f32(page.width),
                format_f32(page.height),
                font_dict,
                contents_ref,
            );
            (page.page_id, data.into_bytes())
        }).collect();
        let page_ids: Vec<u32> = page_objects.iter().map(|(id, _)| *id).collect();
        for (id, data) in page_objects {
            self.add_object(id, data);
        }

        // Build the catalog
        let catalog_data = format!(
            "<< /Type /Catalog /Pages {} 0 R >>",
            self.pages_id
        );
        self.add_object(self.catalog_id, catalog_data.into_bytes());

        // Build the pages dictionary
        let kids: String = page_ids
            .iter()
            .map(|id| format!("{} 0 R", id))
            .collect::<Vec<_>>()
            .join(" ");
        let pages_data = format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids,
            page_ids.len()
        );
        self.add_object(self.pages_id, pages_data.into_bytes());

        // Build Info dictionary if metadata is set
        let info_id = if self.info_title.is_some() || self.info_author.is_some() {
            let id = self.alloc_id();
            let mut info = String::from("<< ");
            if let Some(title) = &self.info_title {
                info.push_str(&format!("/Title ({}) ", escape_pdf_str(title)));
            }
            if let Some(author) = &self.info_author {
                info.push_str(&format!("/Author ({}) ", escape_pdf_str(author)));
            }
            info.push_str("/Producer (lexical-pdf) ");
            info.push_str(">>");
            self.add_object(id, info.into_bytes());
            Some(id)
        } else {
            None
        };

        // Now write the PDF
        let mut buf = Vec::new();

        // Header
        buf.extend_from_slice(b"%PDF-1.4\n");
        buf.extend_from_slice(b"%\xe2\xe3\xcf\xd3\n");

        // Sort objects by ID for deterministic output
        self.objects.sort_by_key(|o| o.id);

        // Write objects, recording offsets
        let mut offsets: Vec<(u32, usize)> = Vec::new();
        for obj in &self.objects {
            offsets.push((obj.id, buf.len()));
            write!(&mut buf, "{} 0 obj\n", obj.id).unwrap();
            buf.extend_from_slice(&obj.data);
            buf.extend_from_slice(b"\nendobj\n");
        }

        // Write xref table
        let xref_offset = buf.len();
        let max_id = offsets.iter().map(|(id, _)| *id).max().unwrap_or(0);

        write!(&mut buf, "xref\n0 {}\n", max_id + 1).unwrap();

        // Entry 0: free object
        buf.extend_from_slice(b"0000000000 65535 f \n");

        // Build a map of id -> offset
        let mut offset_map = vec![0usize; (max_id + 1) as usize];
        for (id, offset) in &offsets {
            offset_map[*id as usize] = *offset;
        }

        for id in 1..=max_id {
            write!(&mut buf, "{:010} 00000 n \n", offset_map[id as usize]).unwrap();
        }

        // Trailer
        let info_ref = match info_id {
            Some(id) => format!(" /Info {} 0 R", id),
            None => String::new(),
        };
        write!(
            &mut buf,
            "trailer\n<< /Size {} /Root {} 0 R{} >>\n",
            max_id + 1,
            self.catalog_id,
            info_ref
        )
        .unwrap();

        write!(&mut buf, "startxref\n{}\n%%EOF\n", xref_offset).unwrap();

        buf
    }
}

