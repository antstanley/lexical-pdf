# lexical-pdf

Convert Lexical editor JSON to PDF — in the browser, in Node, or from the CLI.

## What this is

A Rust library compiled to WebAssembly, wrapped in a TypeScript package published as `lexical-pdf` on npm. It takes a Lexical `EditorState` JSON object and returns PDF bytes.

## Repository layout

```
lexical-pdf/
├── crates/lexical-pdf/          # Rust crate (core logic + WASM bindings)
│   ├── src/
│   │   ├── lib.rs               # Public API: generate_pdf(), version()
│   │   ├── wasm.rs              # wasm-bindgen exports
│   │   ├── config.rs            # PdfConfig, PageConfig, StyleConfig, all defaults
│   │   ├── lexical/
│   │   │   ├── types.rs         # Serde types for Lexical EditorState
│   │   │   └── walker.rs        # Tree walker: EditorState → Vec<LayoutElement>
│   │   ├── layout/
│   │   │   ├── elements.rs      # LayoutElement enum, StyledSpan
│   │   │   ├── text.rs          # Word wrapping, TextLine, TextRun
│   │   │   └── pagination.rs    # Page breaking, positioned boxes
│   │   └── pdf/
│   │       ├── encoding.rs      # WinAnsi encoding, zlib, escape/format helpers
│   │       ├── fonts.rs         # Char widths for 12 standard PDF font variants
│   │       ├── objects.rs       # PdfDocument: object IDs, pages, fonts, xref
│   │       ├── render.rs        # render(): Vec<Page> → PDF bytes
│   │       └── stream.rs        # ContentStream: PostScript operator builder
│   └── tests/
│       ├── fixtures/            # 12 sample Lexical JSON documents
│       ├── encoding.rs
│       ├── font_metrics.rs
│       ├── text_layout.rs
│       ├── walker.rs
│       ├── pagination.rs
│       ├── pdf_writer.rs
│       └── integration.rs
│
├── packages/lexical-pdf/        # TypeScript npm package
│   ├── src/
│   │   ├── index.ts             # generatePdf(), init(), version()
│   │   ├── types.ts             # PdfConfig, PageConfig, Margins TS types
│   │   ├── worker.ts            # Web Worker entry point
│   │   └── worker-api.ts        # createPdfWorker() — Worker thread wrapper
│   ├── wasm/                    # wasm-bindgen output (generated, not committed)
│   ├── dist/                    # tsdown bundle output (generated, not committed)
│   ├── test/
│   │   ├── unit/api.test.ts     # Vitest: 5 tests against wasm-bindgen directly
│   │   └── e2e/
│   │       ├── browser.spec.ts  # Playwright: 5 tests in real Chromium
│   │       ├── index.html       # Test harness loading dist/index.mjs
│   │       └── global.d.ts      # Window type augmentation
│   ├── package.json
│   ├── tsconfig.json
│   ├── tsdown.config.ts         # Bundler config (ESM, WASM plugin)
│   ├── vitest.config.ts
│   └── playwright.config.ts
│
├── scripts/
│   └── build-wasm.sh            # cargo build → wasm-bindgen → wasm-opt
│
├── docs/
│   ├── OVERVIEW.md              # This file
│   ├── CONTRIBUTING.md          # How to set up, build, test, lint
│   ├── ARCHITECTURE.md          # Pipeline, module responsibilities, data flow
│   ├── PUBLISHING.md            # How to release the npm package
│   ├── specs/lexical-pdf.md     # Full specification (input format, API, non-goals)
│   └── plans/                   # Historical design & implementation plans
│
├── Cargo.toml                   # Rust workspace root
├── package.json                 # npm workspace root ("workspaces": ["packages/*"])
└── .config/nextest.toml         # cargo-nextest runner config
```

## Key concepts

**Three-phase pipeline** (all in Rust):
1. **Parse**: Serde deserializes Lexical JSON → `EditorState` struct
2. **Walk**: `walker.rs` converts the Lexical node tree → flat `Vec<LayoutElement>`
3. **Layout + Render**: Measure text, wrap lines, paginate into pages, emit PDF bytes

**Two build targets**:
- `wasm32-unknown-unknown` — the WASM binary used by the npm package
- Native (x86_64/aarch64) — for `cargo test` and future CLI

**Two npm entry points**:
- `lexical-pdf` (main) — `generatePdf()`, `version()`, `init()`
- `lexical-pdf/worker` — Web Worker entry that loads WASM independently

## Quick reference

| Task | Command | Where |
|------|---------|-------|
| Build everything | `npm run build` | `packages/lexical-pdf/` |
| Build WASM only | `npm run build:wasm` | `packages/lexical-pdf/` |
| Build TS only | `npm run build:js` | `packages/lexical-pdf/` |
| Rust tests | `cargo nextest run` | repo root |
| TS unit tests | `npm test` | `packages/lexical-pdf/` |
| Browser e2e tests | `npm run test:e2e` | `packages/lexical-pdf/` |
| All TS tests | `npm run test:all` | `packages/lexical-pdf/` |
| Format | `npm run format` | `packages/lexical-pdf/` |
| Lint | `npm run lint` | `packages/lexical-pdf/` |
