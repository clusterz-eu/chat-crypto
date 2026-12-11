#!/usr/bin/env bash
# Builds the WebAssembly package into dist/open-vodozemac-<version>.tgz. Needs
# the wasm32-unknown-unknown Rust target and wasm-bindgen-cli at the
# wasm-bindgen version rust/Cargo.toml pins.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --manifest-path rust/Cargo.toml --release --target wasm32-unknown-unknown --features wasm
rm -rf web/pkg
wasm-bindgen --target web --out-dir web/pkg --out-name open_vodozemac \
  rust/target/wasm32-unknown-unknown/release/open_vodozemac.wasm
cp web/package.json LICENSE web/pkg/
mkdir -p dist
(cd web/pkg && npm pack --pack-destination ../../dist)
