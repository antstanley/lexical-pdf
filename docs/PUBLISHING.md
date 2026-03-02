# Publishing

## What gets published

The npm package `lexical-pdf` ships only the `dist/` directory:

```
dist/
├── index.mjs              # Main entry — generatePdf(), version(), init()
├── index.d.mts            # TypeScript declarations
├── worker.mjs             # Web Worker entry point
├── worker.d.mts           # Worker type declarations
├── lexical_pdf-*.mjs      # Internal WASM glue (wasm-bindgen output, bundled)
└── lexical_pdf_bg.wasm    # WASM binary
```

Controlled by `"files": ["dist"]` in `package.json`.

Two export paths:
```json
{
  ".":        { "import": "./dist/index.mjs", "types": "./dist/index.d.mts" },
  "./worker": { "import": "./dist/worker.mjs", "types": "./dist/worker.d.mts" }
}
```

## Pre-publish checklist

```bash
cd packages/lexical-pdf

# 1. Ensure clean working tree
git status

# 2. Full build from scratch
npm run build

# 3. Run all checks
cargo test                    # Rust tests
npm run test:all              # vitest + playwright
npm run lint                  # oxlint
npm run format:check          # oxfmt

# 4. Inspect what will be published
npm pack --dry-run

# 5. Verify version in package.json matches intended release
cat package.json | grep '"version"'
```

## Publishing to npm

```bash
cd packages/lexical-pdf

# Bump version
npm version patch   # or: minor, major, or explicit version

# Publish
npm publish
```

The package is ESM-only (`"type": "module"`). No CJS build is provided.

## Version management

The npm package version (`packages/lexical-pdf/package.json`) and the Rust crate version (`crates/lexical-pdf/Cargo.toml`) are maintained independently but should be kept in sync for releases. The `version()` API returns the Rust crate version (via `env!("CARGO_PKG_VERSION")`).

## Consumer usage

### Browser (main thread)

```js
import { generatePdf, version } from 'lexical-pdf';

const v = await version();
const pdfBytes = await generatePdf(editorState.toJSON());
// pdfBytes is Uint8Array — save, download, or display
```

WASM loads automatically on first call via `fetch()` relative to `import.meta.url`. No manual `init()` needed.

### Browser (Web Worker)

```js
import { createPdfWorker } from 'lexical-pdf';

const worker = createPdfWorker();
const pdfBytes = await worker.generatePdf(editorState.toJSON());
worker.terminate();
```

The worker loads WASM independently, keeping the main thread free.

### Node.js

The `dist/` bundle uses `fetch()` for WASM loading, which works in Node ≥ 18.
If running in an environment without `fetch` or `import.meta.url` support, import the wasm-bindgen output directly:

```js
import { readFile } from 'node:fs/promises';
import initWasm, { generate_pdf, version } from 'lexical-pdf/wasm/lexical_pdf.js';

const wasmBytes = await readFile('node_modules/lexical-pdf/dist/lexical_pdf_bg.wasm');
await initWasm(wasmBytes);
const pdfBytes = generate_pdf(JSON.stringify({ doc: editorState }));
```

## Configuration

```js
const pdfBytes = await generatePdf(doc, {
  page: {
    size: 'A4',           // 'A4' | 'Letter' | 'Legal'
    orientation: 'Portrait', // 'Portrait' | 'Landscape'
    margins: { top: 72, right: 72, bottom: 72, left: 72 },
  },
  title: 'My Document',
  author: 'Jane Doe',
});
```
