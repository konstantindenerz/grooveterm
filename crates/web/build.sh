#!/bin/sh
# Builds the page into target/web. It works from any static server. Arguments go to cargo.
set -e
cd "$(dirname "$0")/../.."
cargo build -q -p web --release --target wasm32-unknown-unknown "$@"
mkdir -p target/web
cp -R crates/web/page/. target/web/
printf 'const MODULE = "%s"\n' "$(base64 < target/wasm32-unknown-unknown/release/web.wasm | tr -d '\n')" \
    > target/web/module.js
printf 'const VERSION = "v%s"\n' "$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)" >> target/web/module.js
ls -l target/web
