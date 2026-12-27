#!/bin/sh
set -eu
cd "$(dirname "$0")"
PATH="$PWD/build/tools/bin:$PATH"
if [ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen 0.2.130" ]; then
    echo "In ui/, run cargo install wasm-bindgen-cli --version 0.2.130 --locked --root build/tools" >&2
    exit 1
fi
cargo build --release --locked --lib --target wasm32-unknown-unknown
mkdir -p build/web
wasm-bindgen --target web --out-dir build/web target/wasm32-unknown-unknown/release/noortype.wasm
cp ../app/src/main/assets/font/symbols.ttf ../app/src/main/assets/font/Material-LICENSE.txt build/web/
cp web/* ../app/src/main/assets/font/quicksand.ttf ../app/src/main/assets/font/OFL.txt build/web/
