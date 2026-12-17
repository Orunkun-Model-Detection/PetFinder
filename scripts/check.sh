#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
python3 scripts/check_docs.py
python3 scripts/check_notebook.py
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
node tests/model-loader.test.mjs
cargo build -p petfinder-web --target wasm32-unknown-unknown --locked
