# Architecture

## Data flow

```
Lexical EditorState JSON
        │
        ▼
┌─────────────────┐
│  lexical/types   │  Serde deserialization
│  EditorState     │  JSON string → typed Rust structs
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  lexical/walker  │  Tree walking
│  walk()          │  Recursive traversal of node tree
└────────┬────────┘  Decodes text format bitmask (bold, italic, etc.)
         │           Produces flat Vec<LayoutElement>
         ▼
┌─────────────────┐
│  layout/text     │  Text measurement & wrapping
│  wrap_text()     │  Uses font width tables from pdf/fonts
└────────┬────────┘  Handles word breaks, newlines, inline code
         │
         ▼
┌─────────────────┐
│ layout/pagination│  Page breaking
│  paginate()      │  Splits elements across pages
└────────┬────────┘  Heading orphan control, header/footer space
         │           Produces Vec<Page> with positioned boxes
         ▼
┌─────────────────┐
│  pdf/render      │  PDF generation
│  render()        │  Creates PdfDocument, registers fonts
└────────┬────────┘  Emits content streams per page
         │           Adds metadata, xref table, trailer
         ▼
     PDF bytes (Vec<u8>)
```

## Module responsibilities

### `crates/lexical-pdf/src/`

| Module | Role | Key types |
|--------|------|-----------|
| `lib.rs` | Public API | `generate_pdf()`, `generate_pdf_from_json()`, `version()` |
| `wasm.rs` | WASM entry points | `#[wasm_bindgen]` exports wrapping `lib.rs` |
| `config.rs` | Configuration | `PdfConfig`, `PageConfig`, `StyleConfig`, `TextStyle`, `Color` |
| `lexical/types.rs` | Input format | `EditorState`, `RootNode`, `LexicalNode` (Paragraph, Heading, Text, List, Table, ...) |
| `lexical/walker.rs` | Tree → elements | `walk()` — recursive, handles nesting, format bitmask |
| `layout/elements.rs` | Intermediate repr | `LayoutElement` enum (Heading, Paragraph, List, Table, CodeBlock, ...), `StyledSpan` |
| `layout/text.rs` | Text shaping | `wrap_text()` → `Vec<TextLine>`, each containing `Vec<TextRun>` |
| `layout/pagination.rs` | Page layout | `paginate()` → `Vec<Page>`, each containing `Vec<PositionedBox>` |
| `pdf/encoding.rs` | String/byte utils | `to_win_ansi()`, `compress()`, `escape_pdf_str()`, `format_f32()` |
| `pdf/fonts.rs` | Font metrics | `char_width()`, `text_width_pt()`, `pdf_font_name()` — static width tables for 12 variants |
| `pdf/objects.rs` | PDF object model | `PdfDocument` — manages object IDs, pages, fonts, emits xref + trailer |
| `pdf/stream.rs` | Content streams | `ContentStream` — PostScript operators (BT/ET, Tf, Td, Tj, re, rg, etc.) |
| `pdf/render.rs` | Orchestrator | `render()` — ties everything together, iterates pages and boxes |

### `packages/lexical-pdf/src/`

| File | Role |
|------|------|
| `index.ts` | Main export. Lazy-loads WASM, wraps `generate_pdf`/`version` as async functions |
| `types.ts` | TypeScript type definitions mirroring Rust config types |
| `worker.ts` | Web Worker entry point. Initializes WASM, handles `onmessage` |
| `worker-api.ts` | `createPdfWorker()` — creates Worker, maps request IDs to Promises |

## Rust crate configuration

```toml
[lib]
crate-type = ["cdylib", "rlib"]   # cdylib for WASM, rlib for native tests

[features]
default = []
wasm = ["wasm-bindgen", "serde-wasm-bindgen", "console_error_panic_hook"]
cli = ["clap"]
```

The `wasm` feature gates all browser-specific code. Native builds (tests, future CLI) use `rlib` without it.

## Dependencies

**Rust** (intentionally minimal for WASM size):
- `serde` + `serde_json` — JSON deserialization
- `flate2` — zlib compression for PDF content streams
- `wasm-bindgen` — JS↔Rust bridge (feature-gated)

**TypeScript** (dev only — nothing ships to consumers):
- `tsdown` — bundler (Rolldown-based)
- `rolldown-plugin-wasm` — emits `.wasm` as separate file
- `vitest` — unit test runner
- `@playwright/test` — browser e2e test runner
- `oxfmt` — formatter
- `oxlint` — linter

## Font strategy

Phase 1 uses the 14 standard PDF fonts (built into every PDF reader, no embedding needed):

| Family | Normal | Bold | Italic | Bold-Italic |
|--------|--------|------|--------|-------------|
| Serif | Times-Roman | Times-Bold | Times-Italic | Times-BoldItalic |
| SansSerif | Helvetica | Helvetica-Bold | Helvetica-Oblique | Helvetica-BoldOblique |
| Monospace | Courier | Courier-Bold | Courier-Oblique | Courier-BoldOblique |

Character widths for all 256 WinAnsi code points are compiled as static arrays in `pdf/fonts.rs`.

## PDF output format

- PDF version 1.4
- WinAnsi text encoding (UTF-8 → WinAnsi mapping in `encoding.rs`, unmapped chars → `?`)
- Zlib-compressed content streams
- Standard 14 fonts (no embedding)
- Object structure: Catalog → Pages → Page[] → ContentStream + Font resources

## WASM considerations

- WASM loads via `fetch()` in browsers (wasm-bindgen default for `--target web`)
- In Node.js, WASM bytes must be passed manually to `init()` since `fetch()` doesn't work with `file://`
- The tsdown bundle resolves the `.wasm` file relative to `import.meta.url`
- The Worker entry (`worker.mjs`) loads WASM independently from the main thread
- Release profile optimizes for size: `opt-level = "z"`, `lto = true`, `codegen-units = 1`
