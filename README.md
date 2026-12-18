# HelixTSV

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

The scanner uses SSE2 on x86_64, NEON on aarch64 SIMD128 on wasm32 with +simd128, and memchr on other targets.
Delimiters are literal bytes. There is no CSV quoting or type inference.
See [design notes](docs/DESIGN.md) for scope and provenance.

See the [benchmark guide and measurements](docs/BENCHMARKS.md).
