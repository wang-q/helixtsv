# HelixTSV

[![Build](https://github.com/wang-q/helixtsv/actions/workflows/build.yml/badge.svg)](https://github.com/wang-q/helixtsv/actions/workflows/build.yml) · [API](https://wang-q.github.io/helixtsv/) · [Releases](https://github.com/wang-q/helixtsv/releases)

For local development with Rust 1.97.1 or later, add `helixtsv = { path = "../helixtsv" }` under `[dependencies]` in a sibling project. See [migration notes](https://github.com/wang-q/helixtsv/blob/main/CHANGELOG.md).

Read tab-separated bytes from any Rust reader. Fields use one-based indices.
A borrowed row stays valid until the next mutable operation on the reader.

```rust
use helixtsv::{Row, TsvReader};

let mut reader = TsvReader::new(&b"gene\tdepth\r\nABC\t12"[..]);
let header = reader.next_row(b'\t')?.unwrap();
assert_eq!(header.get_bytes(2), Some(&b"depth"[..]));
let row = reader.next_row(b'\t')?.unwrap();
assert_eq!(row.get_bytes(1), Some(&b"ABC"[..]));
# Ok::<(), std::io::Error>(())
```

Fields are raw bytes. Quotes are literal and the caller chooses how to interpret values.
The reader selects SSE2 on x86_64, NEON on aarch64, and SIMD128 on wasm32
when compiled with `+simd128`. Other builds use `memchr2`.

## Documentation

- [Read rows, handle headers and keep records](https://github.com/wang-q/helixtsv/blob/main/docs/GUIDE.md)
- [Buffer management and SIMD backends](https://github.com/wang-q/helixtsv/blob/main/docs/DESIGN.md)
- [Optimization experiments and design decisions](https://github.com/wang-q/helixtsv/blob/main/docs/OPTIMIZATION.md)
- [Reproduce the native and WebAssembly benchmarks](https://github.com/wang-q/helixtsv/blob/main/docs/BENCHMARKS.md)
