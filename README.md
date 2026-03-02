# lexical-pdf

Generate PDFs from [Lexical](https://lexical.dev) editor state. Runs in the browser via WebAssembly — no server required.

## Install

```bash
npm install lexical-pdf
```

## Usage

### Generate a PDF

```js
import { generatePdf } from "lexical-pdf";

// Pass your Lexical EditorState JSON
const pdfBytes = await generatePdf(editor.getEditorState().toJSON());

// Download it
const blob = new Blob([pdfBytes], { type: "application/pdf" });
const url = URL.createObjectURL(blob);
const a = document.createElement("a");
a.href = url;
a.download = "document.pdf";
a.click();
```

WASM loads automatically on first call. No setup needed.

### Off the main thread

```js
import { createPdfWorker } from "lexical-pdf";

const worker = createPdfWorker();
const pdfBytes = await worker.generatePdf(editor.getEditorState().toJSON());
worker.terminate();
```

### With options

```js
const pdfBytes = await generatePdf(doc, {
  title: "My Document",
  author: "Jane Doe",
  page: {
    size: "Letter",       // "A4" | "Letter" | "Legal"
    orientation: "Portrait",
    margins: { top: 72, right: 72, bottom: 72, left: 72 },
  },
});
```

## API

| Function | Description |
|----------|-------------|
| `generatePdf(doc, config?, images?)` | Returns `Promise<Uint8Array>` of PDF bytes |
| `createPdfWorker(url?)` | Returns a `PdfWorker` with `generatePdf()`, `version()`, `terminate()` |
| `version()` | Returns `Promise<string>` — library version |
| `init()` | Pre-loads WASM. Optional — called automatically on first use |

## Documentation

- **[Overview](docs/OVERVIEW.md)** — Project layout and key concepts
- **[Architecture](docs/ARCHITECTURE.md)** — Pipeline, module responsibilities, data flow
- **[Contributing](docs/CONTRIBUTING.md)** — Setup, building, testing, making changes
- **[Publishing](docs/PUBLISHING.md)** — Release process and consumer usage
- **[Specification](docs/specs/lexical-pdf.md)** — Full spec: input format, config, non-goals

## License

MIT
