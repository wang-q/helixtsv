#!/bin/sh
set -eu
for mode in scalar simd; do
  flags=''
  if [ "$mode" = simd ]; then flags='-Ctarget-feature=+simd128'; fi
  dir=target/$mode/wasm32-unknown-unknown/release
  RUSTFLAGS="$flags" cargo build --locked --release --example wasm_check --target wasm32-unknown-unknown --target-dir target/$mode
  cp "$dir/examples/wasm_check.wasm" target/$mode.wasm
done
node benches/wasm/run.mjs
