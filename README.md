# HelixTSV

Current release: 0.2.0

[![Build](https://github.com/wang-q/helixtsv/actions/workflows/build.yml/badge.svg)](https://github.com/wang-q/helixtsv/actions/workflows/build.yml) · [![Coverage](https://codecov.io/gh/wang-q/helixtsv/branch/main/graph/badge.svg)](https://codecov.io/gh/wang-q/helixtsv) · [API](https://wang-q.github.io/helixtsv/) · [Releases](https://github.com/wang-q/helixtsv/releases)

HelixTSV streams tab-separated bytes from any Rust `Read` source. Use it to
filter records, extract named columns or inspect binary fields without
allocating a string per cell. The reader reuses its input buffer and field
offsets across rows.

**Format boundary.** A tab always separates fields, even inside quotes.
Use a CSV parser if your input needs escaping or quoted multiline fields.

For streaming output, use `copy_remainder_to`. For direct vector output, 0.2.1 or this branch provides `append_remainder_to`.

## Getting started

These examples require Rust 1.97.1 or
later. For a registry dependency, add this to its Cargo.toml.

```toml
[dependencies]
helixtsv = "0.2"
```

See the [migration notes](https://github.com/wang-q/helixtsv/blob/main/CHANGELOG.md)
if you started with the 0.1.0 GitHub release.

### Select rows by column name

Resolve the column once, then compare bytes on each row. Replace the input
slice with a file or a locked stdin handle to use the same loop on a stream.

```rust
use helixtsv::{header::Header, HeaderMode, Row, TsvReader};
use std::io;

fn main() -> io::Result<()> {
    let input = b"#run 7\ngene\tstatus\nABC\tpass\nXYZ\tfail\n";
    let mut reader = TsvReader::new(&input[..]);
    let info = reader.read_header_mode(HeaderMode::HashLines1)?
        .ok_or_else(|| io::Error::other("missing header"))?;
    let header = Header::from_info(info, '\t');
    let status = header.column_number("status")
        .ok_or_else(|| io::Error::other("missing status column"))?;

    let mut passed = 0;
    while let Some(row) = reader.next_row(b'\t')? {
        if row.get_bytes(status) == Some(b"pass".as_slice()) {
            passed += 1;
        }
    }
    assert_eq!(passed, 1);
    Ok(())
}
```

Use `FirstLine` for a plain header, `HashLines1` for comments followed by
column names, or skip the header call to read every row as data.
Column numbers start at **1**. Duplicate names resolve to the last match.

### Keep a row after advancing the reader

`TsvRow` borrows the reader's storage. Use `TsvRecord::copy_from_row` to
keep a snapshot and reuse its allocation when a new row replaces it.

```rust
use helixtsv::{Row, TsvReader, TsvRecord};

fn main() -> std::io::Result<()> {
    let mut reader = TsvReader::new(&b"A\t\xff\t\r\nB\t42"[..]);
    let mut saved = TsvRecord::new();
    reader.for_each_row(b'\t', |row| {
        if row.iter().any(|field| field.is_empty()) {
            saved.copy_from_row(row);
        }
        Ok(())
    })?;
    assert_eq!(saved.get_bytes(2), Some(&b"\xff"[..]));
    assert_eq!(saved.get_bytes(3), Some(&b""[..]));
    assert_eq!(saved.get_bytes(4), None);
    Ok(())
}
```

### Check a TSV stream

Run [the integrity example](https://github.com/wang-q/helixtsv/blob/main/examples/integrity.rs)
from the repository root. It takes the first row as the header and checks
the width of each remaining row without decoding the fields.

```sh
printf 'gene\tdepth\nABC\t12\nXYZ\t\n' | cargo run --quiet --example integrity
# 2 data rows, 2 columns
```

A trailing tab counts as an empty field. A missing tab causes a nonzero
exit with the first mismatched row (one-based) and byte offset (zero-based).

### Try the streaming examples

Run these commands from the repository root. All five programs read stdin.

| Example | Behavior |
| --- | --- |
| `count` | Count all lines, including blank lines and the header, without indexing TSV columns |
| `integrity` | Check each row against the header width |
| `select COLUMN ...` | Emit named columns in argument order, allowing repeats |
| `filter COLUMN VALUE` | Keep the header and rows with an exact byte match |
| `passthrough` | Drop the first line and copy all remaining bytes unchanged |

```sh
printf 'gene\tstatus\tdepth\nABC\tpass\t12\nXYZ\tfail\t5\n' |
  cargo run --quiet --example filter -- status pass |
  cargo run --quiet --example select -- depth gene
```

```text
depth	gene
12	ABC
```

Both column examples expect a UTF-8 header, reject missing requested fields
and write LF line endings. An empty field is valid. Use `passthrough` to
retain the original line endings and any unterminated final row.

## Choosing a read path

| Task | Start with | Work performed |
| --- | --- | --- |
| Inspect whole lines | `for_each_line` | Borrow line contents without decoding |
| Look up several columns | `next_row` and `get_bytes` | Index all field ends once per row |
| Visit every field | `row.iter()` | Walk the offsets in order |
| Stop at a matching row | `while let Some(row) = reader.next_row(...)?` | Leave subsequent rows available |
| Forward data after a header | `copy_remainder_to` | Copy unread bytes with original line endings |

### Input and diagnostics

- LF, CRLF and an unterminated final row are supported. An empty line
  contains one empty field. Rows may have different widths.
  Row readers strip one trailing CR even at EOF without LF. Raw chunks retain it.
- `get_bytes` distinguishes a missing field from an empty slice.
  `get_str` returns `None` for both missing fields and invalid UTF-8.
- Save `reader.position()` before reading a row to get its starting byte
  offset and the number of records already consumed, including headers.
  Add the start of `row.field_range(2)` to locate the second field.
- Lines can span buffer boundaries. The default length is unlimited.
  `reader.set_max_line_len(Some(1 << 20))` limits content to 1 MiB per
  line. An oversized line returns `InvalidData` and can be retried after
  raising the limit.

## Performance

The scanner searches for field separators and newlines together. It uses
SSE2 on x86_64, NEON on aarch64 and SIMD128 on wasm32 when enabled.
Other builds use `memchr2`.

![Native field access throughput in GiB/s](https://raw.githubusercontent.com/wang-q/helixtsv/main/docs/figures/native.svg)

On the 10,000-row, 50-column in-memory fixture, the x86_64 reader reached
**4.02 GiB/s** while visiting every field. The chart compares identical
workloads against the fallback on one machine. Disk I/O, decompression
and numeric conversion are outside the measurement.

For a separate 100-column fixture, scanning each line up to column 3
was faster than indexing every field. At column 100 the indexed reader
was faster. Benchmark the columns your application actually reads.

### Optional AVX2 on x86_64

Enable the `avx2` Cargo feature to try the 32-byte scanner. Each reader checks CPU support once and falls back to SSE2. Portable builds need no global CPU flags. Compare representative workloads with and without the feature before enabling it in an application.

## WebAssembly

For runtimes supporting SIMD128, compile with the target feature enabled.
Omit `RUSTFLAGS` to produce the baseline build.

```sh
rustup target add wasm32-unknown-unknown
RUSTFLAGS="-C target-feature=+simd128" cargo build --release --lib --target wasm32-unknown-unknown
```

The host supplies the input bytes. Run `sh benches/wasm/run.sh` with
Node.js to compare both builds and check their output.

## Development

```sh
cargo test --locked
cargo bench --bench tsv_reader -- simd_compare
cargo bench --bench strategies
```

## Documentation

- [Read rows, handle headers and keep records](https://github.com/wang-q/helixtsv/blob/main/docs/GUIDE.md)
- [Buffer management and SIMD backends](https://github.com/wang-q/helixtsv/blob/main/docs/DESIGN.md)
- [Optimization experiments and design decisions](https://github.com/wang-q/helixtsv/blob/main/docs/OPTIMIZATION.md)
- [Reproduce the native and WebAssembly benchmarks](https://github.com/wang-q/helixtsv/blob/main/docs/BENCHMARKS.md)

## License

[MIT](https://github.com/wang-q/helixtsv/blob/main/LICENSE)

## Record-aligned chunks

Requires 0.2.1 or a checkout of this branch. The published 0.2.0 lacks these APIs.

Use `split_chunks(bytes, n)` for up to n borrowed slices (zero requests one).
For streams, reuse a vector. The byte target is soft because records stay intact.
Both APIs retain original line endings. Handle the header once before dispatch.
The host owns scheduling and output order. Run `cargo run --example parallel -- file.tsv`
to count records in memory with scoped threads.

```rust
use helixtsv::{split_chunks, TsvReader};
let bytes = b"a\r\nb\nlast";
assert_eq!(split_chunks(bytes, 2).concat(), bytes);
let mut reader = TsvReader::new(&bytes[..]);
let mut buf = Vec::new();
assert_eq!(reader.read_chunk(&mut buf, 2)?, 3);
assert_eq!(buf, b"a\r\n");
assert_eq!(reader.position(), (3, 1));
# Ok::<(), std::io::Error>(())
```

On a read or line-limit error, process the completed prefix in the vector
before retrying. The next valid call clears it. Set a line limit to bound
individual records.
