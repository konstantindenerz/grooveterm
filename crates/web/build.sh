#!/bin/sh
# Builds the page into target/web. It works from any static server.
set -e
cd "$(dirname "$0")/../.."
cargo build -q -p web --release --target wasm32-unknown-unknown
mkdir -p target/web
cp crates/web/page/index.html target/web/
printf 'const MODULE = "%s"\n' "$(base64 < target/wasm32-unknown-unknown/release/web.wasm | tr -d '\n')" \
    > target/web/module.js
ls -l target/web
