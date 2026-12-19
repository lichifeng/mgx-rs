#!/usr/bin/env bash
# Rebuild the WebAssembly package used by this page.
#
# Requirements:
#   rustup target add wasm32-unknown-unknown
#   wasm-bindgen CLI matching the wasm-bindgen version in ../wasm (0.2.130)
#
# Set WASM_BINDGEN=/path/to/wasm-bindgen if it is not on PATH.
set -euo pipefail
cd "$(dirname "$0")/.."

WASM_BINDGEN="${WASM_BINDGEN:-wasm-bindgen}"

cargo build -p mgx-wasm --release --target wasm32-unknown-unknown
"$WASM_BINDGEN" --target web --out-dir demo/pkg --out-name mgx_wasm \
    target/wasm32-unknown-unknown/release/mgx_wasm.wasm

# Optional: shrink the binary further (~15-20%).
if command -v wasm-opt >/dev/null 2>&1; then
    wasm-opt -Oz -o demo/pkg/mgx_wasm_bg.wasm demo/pkg/mgx_wasm_bg.wasm
fi

echo "built demo/pkg ($(du -h demo/pkg/mgx_wasm_bg.wasm | cut -f1))"
