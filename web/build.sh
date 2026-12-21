#!/bin/sh
# 러스트 화면을 WASM으로 만들어 app/rs/ 에 놓아요 (index.html이 app/rs/boot.js로 불러요).
# 필요한 것: rustup target add wasm32-unknown-unknown, cargo install wasm-bindgen-cli --version 0.2.130
set -eu
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown -p feather-app
OUT=../app/rs
mkdir -p "$OUT"
wasm-bindgen --target web --no-typescript --out-dir "$OUT" --out-name feather target/wasm32-unknown-unknown/release/feather_app.wasm
echo "만들었어요: $(du -h "$OUT/feather_bg.wasm" | cut -f1) $OUT/feather_bg.wasm"
