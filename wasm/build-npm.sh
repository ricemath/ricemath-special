#!/usr/bin/env bash
# Build the WebAssembly module and put it, with the licence files, into wasm/js/ for `npm pack`.
# Extra arguments go to cargo build (for example --offline). The copied files are git-ignored.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
command -v cargo >/dev/null || PATH="$HOME/.cargo/bin:$PATH"
target_dir=${CARGO_TARGET_DIR:-$root/target}
cargo build --locked --release --target wasm32-unknown-unknown \
  --manifest-path "$root/wasm/Cargo.toml" "$@"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_special_wasm.wasm" \
  "$root/wasm/js/ricemath_special_wasm.wasm"
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$file" "$root/wasm/js/$file"
done
echo "wasm/js: ricemath_special_wasm.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
