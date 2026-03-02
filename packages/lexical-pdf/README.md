# lexical-pdf

Generate PDFs from [Lexical](https://lexical.dev) editor state entirely in the browser. Powered by a Rust PDF engine compiled to WebAssembly.

## Install

```bash
npm install lexical-pdf
```

ESM-only. Works with any bundler that supports `import.meta.url` (Vite, Webpack 5, Rollup, esbuild, etc.).

## Quick start

```js
import { generatePdf } from "lexical-pdf";

const pdfBytes = await generatePdf(editor.getEditorState().toJSON());
```

That's it. WASM loads automatically on first call.

## Download the PDF

```js
import { generatePdf } from "lexical-pdf";

async function downloadPdf(editor) {
  const pdfBytes = await generatePdf(editor.getEditorState().toJSON());
  const blob = new Blob([pdfBytes], { type: "application/pdf" });
  const url = URL.createObjectURL(blob);

  const a = document.createElement("a");
  a.href = url;
  a.download = "document.pdf";
  a.click();
  URL.revokeObjectURL(url);
}
```

## Open in a new tab

```js
const pdfBytes = await generatePdf(editor.getEditorState().toJSON());
const blob = new Blob([pdfBytes], { type: "application/pdf" });
window.open(URL.createObjectURL(blob));
```

## Configuration

All options are optional.

```js
const pdfBytes = await generatePdf(doc, {
  title: "Quarterly Report",
  author: "Jane Doe",
  page: {
    size: "A4",                // "A4" | "Letter" | "Legal"
    orientation: "Portrait",   // "Portrait" | "Landscape"
    margins: {                 // in points (72pt = 1 inch)
      top: 72,
      right: 72,
      bottom: 72,
      left: 72,
    },
  },
});
```

### `PdfConfig`

| Field | Type | Description |
|-------|------|-------------|
| `title` | `string` | PDF document title (metadata) |
| `author` | `string` | PDF document author (metadata) |
| `page` | `PageConfig` | Page layout options |

### `PageConfig`

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `size` | `"A4" \| "Letter" \| "Legal"` | `"A4"` | Page size |
| `orientation` | `"Portrait" \| "Landscape"` | `"Portrait"` | Page orientation |
| `margins` | `Margins` | `72` all sides | Page margins in points |

## Worker API

For large documents, run PDF generation off the main thread:

```js
import { createPdfWorker } from "lexical-pdf";

const worker = createPdfWorker();

// Generate as many PDFs as needed
const pdf1 = await worker.generatePdf(doc1);
const pdf2 = await worker.generatePdf(doc2, { page: { size: "Letter" } });

// Clean up when done
worker.terminate();
```

The worker loads WASM independently — no contention with the main thread.

### `PdfWorker`

| Method | Returns | Description |
|--------|---------|-------------|
| `generatePdf(doc, config?, images?)` | `Promise<Uint8Array>` | Generate PDF bytes |
| `version()` | `Promise<string>` | Library version |
| `terminate()` | `void` | Kill the worker and reject pending calls |

### Custom worker URL

If your bundler places the worker file at a non-standard path:

```js
const worker = createPdfWorker(new URL("./custom-path/worker.mjs", import.meta.url));
```

## React example

```jsx
import { useState } from "react";
import { useLexicalComposerContext } from "@lexical/react/LexicalComposerContext";
import { generatePdf } from "lexical-pdf";

function ExportPdfButton() {
  const [editor] = useLexicalComposerContext();
  const [exporting, setExporting] = useState(false);

  async function handleClick() {
    setExporting(true);
    try {
      const state = editor.getEditorState().toJSON();
      const pdfBytes = await generatePdf(state, {
        title: "Exported Document",
      });
      const blob = new Blob([pdfBytes], { type: "application/pdf" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "document.pdf";
      a.click();
      URL.revokeObjectURL(url);
    } finally {
      setExporting(false);
    }
  }

  return (
    <button onClick={handleClick} disabled={exporting}>
      {exporting ? "Exporting..." : "Export PDF"}
    </button>
  );
}
```

## Svelte 5 example

```svelte
<script>
  import { generatePdf } from "lexical-pdf";

  let { editor } = $props();
  let exporting = $state(false);

  async function handleExport() {
    exporting = true;
    try {
      const state = editor.getEditorState().toJSON();
      const pdfBytes = await generatePdf(state, {
        title: "Exported Document",
      });
      const blob = new Blob([pdfBytes], { type: "application/pdf" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "document.pdf";
      a.click();
      URL.revokeObjectURL(url);
    } finally {
      exporting = false;
    }
  }
</script>

<button onclick={handleExport} disabled={exporting}>
  {exporting ? "Exporting..." : "Export PDF"}
</button>
```

## Pre-loading WASM

By default, WASM loads on the first `generatePdf()` or `version()` call. To load it earlier (e.g., while the user is editing):

```js
import { init } from "lexical-pdf";

// Fire and forget — subsequent calls won't reload
init();
```

## Other functions

```js
import { version } from "lexical-pdf";

const v = await version(); // e.g. "0.1.0"
```

## Supported Lexical nodes

- Paragraphs (with alignment, indentation)
- Headings (h1–h6)
- Text (bold, italic, underline, strikethrough, code, superscript, subscript)
- Links
- Blockquotes
- Lists (ordered, unordered, checklists)
- Code blocks
- Tables
- Horizontal rules
- Images
- Line breaks

## Bundler notes

The package ships as ESM with a `.wasm` file alongside the JS bundles. Most modern bundlers handle this automatically. The WASM file is resolved at runtime relative to `import.meta.url`.

**Vite**: Works out of the box.

**Webpack 5**: Works out of the box. Ensure `experiments.asyncWebAssembly` is not interfering — this package loads WASM manually via `fetch()`, not as a Webpack WASM module.

**Next.js**: Works in client components (`"use client"`). The Worker API requires a browser environment and won't work during SSR.

## License

MIT
