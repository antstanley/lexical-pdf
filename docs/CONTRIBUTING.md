# Contributing

## Prerequisites

- **Rust** (stable, via rustup — not Homebrew)
- **wasm32 target**: `rustup target add wasm32-unknown-unknown`
- **wasm-bindgen CLI**: `cargo install wasm-bindgen-cli`
- **wasm-opt** (optional, for size optimization): `brew install binaryen` or from [binaryen releases](https://github.com/WebAssembly/binaryen/releases)
- **Node.js** ≥ 18
- **npm** ≥ 9

## Initial setup

```bash
# Clone and install
git clone <repo-url> && cd lexical-pdf
npm install                          # installs root + workspace deps

# Build WASM + TS
cd packages/lexical-pdf
npm run build                        # build:wasm then build:js

# Install Playwright browser (first time only)
npx playwright install chromium
```

## Build commands

All commands run from `packages/lexical-pdf/`:

```bash
npm run build          # Full build: WASM → wasm-bindgen → tsdown → copy .wasm
npm run build:wasm     # Rust → WASM only (runs scripts/build-wasm.sh)
npm run build:js       # tsdown bundle + copy .wasm to dist/
```

The build pipeline:
1. `cargo build --target wasm32-unknown-unknown --release --features wasm`
2. `wasm-bindgen` generates JS glue + `.d.ts` → `packages/lexical-pdf/wasm/`
3. `wasm-opt -Oz` shrinks the binary (skipped if not installed)
4. `tsdown` bundles `src/index.ts` and `src/worker.ts` → `dist/`
5. `.wasm` file is copied from `wasm/` to `dist/`

## Testing

### Rust tests

```bash
# From repo root
cargo test                    # standard runner
cargo nextest run             # faster parallel runner (if installed)
```

Test files in `crates/lexical-pdf/tests/`:
- `encoding.rs` — WinAnsi encoding, float formatting, string escaping
- `font_metrics.rs` — character widths, text measurement, font name mapping
- `text_layout.rs` — word wrapping algorithm
- `walker.rs` — Lexical tree traversal, format bitmask decoding
- `pagination.rs` — page breaking logic
- `pdf_writer.rs` — PDF object generation, xref table
- `integration.rs` — end-to-end with fixture JSON files from `tests/fixtures/`

### TypeScript unit tests (vitest)

```bash
cd packages/lexical-pdf
npm test                      # or: npx vitest run
```

Tests in `test/unit/api.test.ts` import the wasm-bindgen output directly (not the tsdown bundle) and pass WASM bytes manually via `readFile`. This tests the raw WASM API in Node.js.

Tests:
- `version()` returns a semver string
- `default_config()` returns an object with expected keys
- `generate_pdf()` with empty doc → valid `%PDF-` header
- `generate_pdf()` with paragraph → PDF larger than empty
- `generate_pdf()` with invalid JSON → throws

### Browser e2e tests (Playwright)

```bash
cd packages/lexical-pdf
npm run test:e2e              # or: npx playwright test
```

Requires a prior `npm run build` (tests use `dist/`). Playwright serves the project directory on port 3033 and opens `test/e2e/index.html`, which loads `dist/index.mjs` as an ES module and exposes the API on `window.lexicalPdf`.

Tests in `test/e2e/browser.spec.ts`:
- `version()` returns a non-empty string
- `generatePdf()` with paragraph → PDF header in returned bytes
- `generatePdf()` with empty doc → valid PDF
- Worker API: `createPdfWorker()` → `version()` + `generatePdf()` → `terminate()`
- Circular reference input → rejection (tests JSON.stringify error path)

### Run everything

```bash
cd packages/lexical-pdf
npm run test:all              # vitest then playwright
```

## Linting and formatting

```bash
cd packages/lexical-pdf
npm run lint                  # oxlint — zero-config linter
npm run lint:fix              # oxlint --fix
npm run format                # oxfmt — formats all JS/TS/HTML in place
npm run format:check          # oxfmt --check — CI-friendly (exits non-zero if unformatted)
```

For Rust:
```bash
cargo fmt                     # rustfmt
cargo clippy                  # lint
```

## Making changes

### Rust changes (crates/lexical-pdf/)

1. Edit Rust source in `crates/lexical-pdf/src/`
2. Run `cargo test` to validate
3. Rebuild WASM: `cd packages/lexical-pdf && npm run build:wasm`
4. Rebuild TS bundle: `npm run build:js`
5. Run TS tests: `npm run test:all`

### TypeScript changes (packages/lexical-pdf/src/)

1. Edit TypeScript source in `packages/lexical-pdf/src/`
2. Rebuild: `npm run build:js`
3. Run tests: `npm run test:all`
4. Format: `npm run format`

### Adding a new Lexical node type

1. Add the variant to the `LexicalNode` enum in `crates/lexical-pdf/src/lexical/types.rs`
2. Handle it in the `walk_node()` function in `crates/lexical-pdf/src/lexical/walker.rs`
3. If it needs a new layout element, add a variant to `LayoutElement` in `crates/lexical-pdf/src/layout/elements.rs`
4. Handle measurement/pagination in `crates/lexical-pdf/src/layout/pagination.rs`
5. Handle rendering in `crates/lexical-pdf/src/pdf/render.rs`
6. Add a test fixture JSON in `crates/lexical-pdf/tests/fixtures/`
7. Add integration test in `crates/lexical-pdf/tests/integration.rs`

### Adding a new config option

1. Add the field to the relevant struct in `crates/lexical-pdf/src/config.rs`
2. Add a `Default` value
3. If it affects the TypeScript API, mirror it in `packages/lexical-pdf/src/types.ts`
4. Rebuild everything and test

## Project conventions

- **Rust**: Follow standard `rustfmt` + `clippy` conventions
- **TypeScript**: Double quotes, trailing commas (enforced by oxfmt)
- **Commits**: Conventional commits — `feat:`, `fix:`, `build:`, `test:`, `docs:`
- **Dependencies**: Keep Rust deps minimal (WASM size matters). No `regex`.
- **Errors**: Return `Result<T, String>` from Rust public API. WASM layer converts to `JsValue`.
- **Testing**: Every Rust module has a corresponding test file. TS tests cover the WASM boundary.
