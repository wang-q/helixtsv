#!/bin/sh
set -eu
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tar -xzf "target/package/helixtsv-$version.crate" -C "$tmp"
mkdir "$tmp/src"
printf '[package]\nname="consumer"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nhelixtsv={path="helixtsv-%s"}\n' "$version" > "$tmp/Cargo.toml"
touch "$tmp/src/lib.rs"
cp -r tests "$tmp/tests"
cargo test --manifest-path "$tmp/Cargo.toml" --tests
cargo test --manifest-path "$tmp/Cargo.toml" --tests --features helixtsv/avx2
