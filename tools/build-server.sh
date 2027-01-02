#!/bin/sh
# Rebuilds apps/server/rust/server.wasm, and the server.js that connects it, from crates/server. Needs rustup, which fetches the
# pinned toolchain itself, and wasm-bindgen 0.2.131 from github.com/wasm-bindgen/wasm-bindgen/releases, on the PATH or in WASM_BINDGEN_BIN.
# Only needed after changing crates/server or crates/slots. The built files are committed, so running the app needs no Rust.
set -eu
cd "$(dirname "$0")/../crates/server"
OUT=../../apps/server/rust
# Same bytes on every machine, as in build-slots.sh.
STD="$(rustc --print sysroot)/lib/rustlib/src/rust"
COMMIT="$(rustc -vV | sed -n 's/^commit-hash: //p')"
RUSTC_WRAPPER="$(cd ../../tools && pwd)/same-rustc.sh" \
RUSTFLAGS="--remap-path-prefix=$(cd .. && pwd)=crates --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$STD=/rustc/$COMMIT" \
  cargo build --release --locked --target wasm32-unknown-unknown
# Function names only help when reading a crash. To see them in one, build without --remove-name-section, and don't commit that.
"${WASM_BINDGEN_BIN:-wasm-bindgen}" --target web --experimental-reset-state-function --remove-name-section --out-name server --out-dir "$OUT" \
  "${CARGO_TARGET_DIR:-../target}/wasm32-unknown-unknown/release/server.wasm"
mv "$OUT/server_bg.wasm" "$OUT/server.wasm"
rm "$OUT/server_bg.wasm.d.ts"
wc -c "$OUT/server.wasm"
