#!/usr/bin/env bash
# Builds the Rust core to WebAssembly (web/pkg/) and the native `silbot` CLI.
set -euo pipefail
cd "$(dirname "$0")"

if command -v wasm-pack >/dev/null 2>&1; then
  # run from inside rust/ so rust/.cargo/config.toml (wasm stack size) applies
  (cd rust/crates/silbot-core && wasm-pack build --release --target web --out-dir ../../../web/pkg --no-typescript)
  rm -f web/pkg/.gitignore web/pkg/package.json web/pkg/README.md
else
  # Fallback: plain cargo + wasm-bindgen-cli (must be version 0.2.100).
  (cd rust && cargo build -p silbot-core --lib --release --target wasm32-unknown-unknown)
  wasm-bindgen rust/target/wasm32-unknown-unknown/release/silbot_core.wasm --out-dir web/pkg --target web
fi
(cd rust && cargo build --release -p silbot-cli)
echo "Built web/pkg and rust/target/release/silbot."
echo "Serve the web view with:  cd web && python3 -m http.server 8000"
