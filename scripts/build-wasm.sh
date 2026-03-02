#!/usr/bin/env bash
set -euo pipefail

# Ensure rustup-managed toolchain is used (not Homebrew's)
if [ -d "$HOME/.rustup/toolchains" ]; then
    TOOLCHAIN_BIN="$(rustup which rustc 2>/dev/null | xargs dirname 2>/dev/null || true)"
    if [ -n "$TOOLCHAIN_BIN" ]; then
        export PATH="$TOOLCHAIN_BIN:$PATH"
    fi
fi

# Resolve paths relative to the repo root (where this script lives under scripts/)
REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CRATE_DIR="$REPO_ROOT/crates/lexical-pdf"
OUT_DIR="$REPO_ROOT/packages/lexical-pdf/wasm"
WASM_TARGET="wasm32-unknown-unknown"

echo "==> Building Rust to WASM..."
cargo build --target "$WASM_TARGET" --release --features wasm \
    --manifest-path "$CRATE_DIR/Cargo.toml"

WASM_FILE="$REPO_ROOT/target/$WASM_TARGET/release/lexical_pdf.wasm"

echo "==> Running wasm-bindgen..."
mkdir -p "$OUT_DIR"
wasm-bindgen "$WASM_FILE" \
    --out-dir "$OUT_DIR" \
    --target web \
    --typescript

echo "==> Optimizing with wasm-opt..."
WASM_BG="$OUT_DIR/lexical_pdf_bg.wasm"
if command -v wasm-opt &>/dev/null; then
    wasm-opt -Oz "$WASM_BG" -o "$WASM_BG"
    echo "    wasm-opt done"
else
    echo "    wasm-opt not found, skipping (install binaryen for smaller output)"
fi

echo "==> WASM build complete"
ls -lh "$OUT_DIR"
