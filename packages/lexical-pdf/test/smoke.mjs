// Run with: node packages/lexical-pdf/test/smoke.mjs
//
// The wasm-bindgen --target web glue uses fetch() which doesn't support
// file:// URLs in Node.js. So we import the wasm-bindgen output directly
// (before tsdown bundling) and pass the WASM bytes manually.

import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const __dirname = dirname(fileURLToPath(import.meta.url));
const wasmDir = join(__dirname, '..', 'wasm');

// Import the wasm-bindgen glue directly (not the tsdown bundle)
const { default: initWasm, version, generate_pdf } = await import(
  join(wasmDir, 'lexical_pdf.js')
);

async function main() {
  console.log('Testing init...');
  const wasmBytes = await readFile(join(wasmDir, 'lexical_pdf_bg.wasm'));
  await initWasm(wasmBytes);
  console.log('  init() OK');

  console.log('Testing version...');
  const v = version();
  console.log(`  version: ${v}`);

  console.log('Testing generatePdf...');
  const doc = { root: { type: 'root', version: 1, children: [], direction: 'ltr' } };
  const json = JSON.stringify({ doc });
  const bytes = generate_pdf(json);
  console.log(`  PDF bytes: ${bytes.length}`);

  // Verify it starts with %PDF
  const header = new TextDecoder().decode(new Uint8Array(bytes).slice(0, 5));
  if (header !== '%PDF-') {
    throw new Error(`Expected PDF header, got: ${header}`);
  }
  console.log('  PDF header OK');

  console.log('\nAll smoke tests passed!');
}

main().catch((err) => {
  console.error('FAIL:', err);
  process.exit(1);
});
