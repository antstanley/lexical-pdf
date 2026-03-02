import type { PdfConfig, SerializedEditorState } from './types.js';

// These will be populated by the WASM glue after init
let wasmModule: typeof import('../wasm/lexical_pdf.js') | null = null;
let initPromise: Promise<void> | null = null;

async function ensureInit(): Promise<void> {
  if (wasmModule) return;
  if (initPromise) return initPromise;

  initPromise = (async () => {
    const mod = await import('../wasm/lexical_pdf.js');
    await mod.default();
    wasmModule = mod;
  })();

  return initPromise;
}

/**
 * Pre-load the WASM module. Optional — called automatically on first use.
 */
export async function init(): Promise<void> {
  await ensureInit();
}

/**
 * Generate PDF bytes from a Lexical EditorState JSON object.
 */
export async function generatePdf(
  doc: SerializedEditorState,
  config?: Partial<PdfConfig>,
  images?: Record<string, Uint8Array>,
): Promise<Uint8Array> {
  await ensureInit();
  const json = JSON.stringify({ doc, config, images });
  const bytes = wasmModule!.generate_pdf(json);
  return new Uint8Array(bytes);
}

/**
 * Get the library version.
 */
export async function version(): Promise<string> {
  await ensureInit();
  return wasmModule!.version();
}

export type { PdfConfig, PageConfig, Margins, SerializedEditorState } from './types.js';
export { createPdfWorker, type PdfWorker } from './worker-api.js';
