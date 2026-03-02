use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfConfig {
    pub page: PageConfig,
    pub style: StyleConfig,
    pub header: Option<HeaderFooter>,
    pub footer: Option<HeaderFooter>,
    pub unknown_node: UnknownNodeBehavior,
    pub title: Option<String>,
    pub author: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageConfig {
    pub size: PageSize,
    pub margins: Margins,
    pub orientation: Orientation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PageSize {
    A4,
    Letter,
    Legal,
    Custom(f32, f32),
}

impl PageSize {
    pub fn dimensions(&self) -> (f32, f32) {
        match self {
            PageSize::A4 => (595.28, 841.89),
            PageSize::Letter => (612.0, 792.0),
            PageSize::Legal => (612.0, 1008.0),
            PageSize::Custom(w, h) => (*w, *h),
        }
    }
}

impl PageConfig {
    pub fn width(&self) -> f32 {
        let (w, h) = self.size.dimensions();
        match self.orientation {
            Orientation::Portrait => w,
            Orientation::Landscape => h,
        }
    }

    pub fn height(&self) -> f32 {
        let (w, h) = self.size.dimensions();
        match self.orientation {
            Orientation::Portrait => h,
            Orientation::Landscape => w,
        }
    }

    pub fn content_width(&self) -> f32 {
        self.width() - self.margins.left - self.margins.right
    }

    pub fn content_height(&self) -> f32 {
        self.height() - self.margins.top - self.margins.bottom
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Margins {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleConfig {
    pub body: TextStyle,
    pub h1: TextStyle,
    pub h2: TextStyle,
    pub h3: TextStyle,
    pub h4: TextStyle,
    pub h5: TextStyle,
    pub h6: TextStyle,
    pub blockquote: BlockquoteStyle,
    pub code_block: CodeBlockStyle,
    pub code_inline: InlineCodeStyle,
    pub link: LinkStyle,
    pub list: ListStyle,
    pub table: TableStyle,
    pub image: ImageStyle,
    pub hr: HrStyle,
    pub callout: CalloutStyle,
    pub highlight: HighlightStyle,
    pub checklist: ChecklistStyle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextStyle {
    pub font_family: FontFamily,
    pub font_size: f32,
    pub line_height: f32,
    pub color: Color,
    pub margin_top: f32,
    pub margin_bottom: f32,
}

impl Default for TextStyle {
    fn default() -> Self {
        TextStyle {
            font_family: FontFamily::Serif,
            font_size: 11.0,
            line_height: 1.5,
            color: Color::BLACK,
            margin_top: 0.0,
            margin_bottom: 8.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FontFamily {
    Serif,
    SansSerif,
    Monospace,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Color {
    pub const BLACK: Color = Color { r: 0.0, g: 0.0, b: 0.0 };
    pub const WHITE: Color = Color { r: 1.0, g: 1.0, b: 1.0 };
    pub const GRAY: Color = Color { r: 0.5, g: 0.5, b: 0.5 };
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockquoteStyle {
    pub text: TextStyle,
    pub border_left_width: f32,
    pub border_left_color: Color,
    pub padding_left: f32,
    pub background_color: Option<Color>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeBlockStyle {
    pub text: TextStyle,
    pub background_color: Color,
    pub border_radius: f32,
    pub padding: Padding,
    pub show_language_label: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InlineCodeStyle {
    pub font_family: FontFamily,
    pub background_color: Option<Color>,
    pub padding_horizontal: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkStyle {
    pub color: Color,
    pub underline: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListStyle {
    pub text: TextStyle,
    pub indent: f32,
    pub bullet_char: String,
    pub number_format: NumberFormat,
    pub item_spacing: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NumberFormat {
    Period,
    Paren,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChecklistStyle {
    pub checked_char: String,
    pub unchecked_char: String,
    pub checked_text_color: Option<Color>,
    pub checked_strikethrough: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighlightStyle {
    pub background_color: Color,
    pub padding_horizontal: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableStyle {
    pub header_background: Color,
    pub header_text: TextStyle,
    pub cell_text: TextStyle,
    pub cell_padding: Padding,
    pub border_width: f32,
    pub border_color: Color,
    pub stripe_color: Option<Color>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageStyle {
    pub max_width_ratio: f32,
    pub caption_text: TextStyle,
    pub alignment: HorizontalAlign,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HrStyle {
    pub width_ratio: f32,
    pub thickness: f32,
    pub color: Color,
    pub margin_vertical: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalloutStyle {
    pub text: TextStyle,
    pub background_color: Color,
    pub border_left_width: f32,
    pub border_left_color: Color,
    pub padding: Padding,
    pub emoji_size: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Padding {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HorizontalAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Orientation {
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum UnknownNodeBehavior {
    Skip,
    Placeholder,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderFooter {
    pub left: Option<String>,
    pub center: Option<String>,
    pub right: Option<String>,
    pub font_size: f32,
    pub color: Color,
}

// --- Defaults ---

impl Default for PdfConfig {
    fn default() -> Self {
        PdfConfig {
            page: PageConfig {
                size: PageSize::A4,
                margins: Margins { top: 72.0, right: 72.0, bottom: 72.0, left: 72.0 },
                orientation: Orientation::Portrait,
            },
            style: StyleConfig::default(),
            header: None,
            footer: Some(HeaderFooter {
                left: None,
                center: None,
                right: Some("{page}".into()),
                font_size: 9.0,
                color: Color::GRAY,
            }),
            unknown_node: UnknownNodeBehavior::Skip,
            title: None,
            author: None,
        }
    }
}

impl Default for StyleConfig {
    fn default() -> Self {
        let body = TextStyle {
            font_family: FontFamily::Serif,
            font_size: 11.0,
            line_height: 1.5,
            color: Color::BLACK,
            margin_top: 0.0,
            margin_bottom: 8.0,
        };
        StyleConfig {
            body: body.clone(),
            h1: TextStyle { font_size: 24.0, margin_top: 24.0, margin_bottom: 12.0, ..body.clone() },
            h2: TextStyle { font_size: 20.0, margin_top: 20.0, margin_bottom: 10.0, ..body.clone() },
            h3: TextStyle { font_size: 16.0, margin_top: 16.0, margin_bottom: 8.0, ..body.clone() },
            h4: TextStyle { font_size: 14.0, margin_top: 14.0, margin_bottom: 7.0, ..body.clone() },
            h5: TextStyle { font_size: 12.0, margin_top: 12.0, margin_bottom: 6.0, ..body.clone() },
            h6: TextStyle { font_size: 11.0, margin_top: 11.0, margin_bottom: 6.0, ..body.clone() },
            blockquote: BlockquoteStyle {
                text: TextStyle { font_size: 11.0, color: Color { r: 0.3, g: 0.3, b: 0.3 }, ..body.clone() },
                border_left_width: 3.0,
                border_left_color: Color { r: 0.8, g: 0.8, b: 0.8 },
                padding_left: 12.0,
                background_color: None,
            },
            code_block: CodeBlockStyle {
                text: TextStyle { font_family: FontFamily::Monospace, font_size: 10.0, line_height: 1.4, ..body.clone() },
                background_color: Color { r: 0.96, g: 0.96, b: 0.96 },
                border_radius: 4.0,
                padding: Padding { top: 8.0, right: 10.0, bottom: 8.0, left: 10.0 },
                show_language_label: true,
            },
            code_inline: InlineCodeStyle {
                font_family: FontFamily::Monospace,
                background_color: Some(Color { r: 0.94, g: 0.94, b: 0.94 }),
                padding_horizontal: 2.0,
            },
            link: LinkStyle {
                color: Color { r: 0.0, g: 0.4, b: 0.8 },
                underline: true,
            },
            list: ListStyle {
                text: body.clone(),
                indent: 24.0,
                bullet_char: "\u{2022}".into(),
                number_format: NumberFormat::Period,
                item_spacing: 4.0,
            },
            table: TableStyle {
                header_background: Color { r: 0.93, g: 0.93, b: 0.93 },
                header_text: TextStyle { font_size: 10.0, ..body.clone() },
                cell_text: TextStyle { font_size: 10.0, ..body.clone() },
                cell_padding: Padding { top: 4.0, right: 6.0, bottom: 4.0, left: 6.0 },
                border_width: 0.5,
                border_color: Color { r: 0.7, g: 0.7, b: 0.7 },
                stripe_color: Some(Color { r: 0.97, g: 0.97, b: 0.97 }),
            },
            image: ImageStyle {
                max_width_ratio: 1.0,
                caption_text: TextStyle { font_size: 9.0, color: Color::GRAY, ..body.clone() },
                alignment: HorizontalAlign::Center,
            },
            hr: HrStyle {
                width_ratio: 1.0,
                thickness: 0.5,
                color: Color { r: 0.8, g: 0.8, b: 0.8 },
                margin_vertical: 16.0,
            },
            callout: CalloutStyle {
                text: body.clone(),
                background_color: Color { r: 0.95, g: 0.95, b: 1.0 },
                border_left_width: 3.0,
                border_left_color: Color { r: 0.4, g: 0.4, b: 0.9 },
                padding: Padding { top: 8.0, right: 12.0, bottom: 8.0, left: 12.0 },
                emoji_size: 16.0,
            },
            highlight: HighlightStyle {
                background_color: Color { r: 1.0, g: 1.0, b: 0.0 },
                padding_horizontal: 1.0,
            },
            checklist: ChecklistStyle {
                checked_char: "\u{2611}".into(),
                unchecked_char: "\u{2610}".into(),
                checked_text_color: Some(Color::GRAY),
                checked_strikethrough: true,
            },
        }
    }
}
