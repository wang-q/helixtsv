#![doc = include_str!("../README.md")]
pub mod header;
pub mod reader;
pub mod record;
mod simd;
pub use header::{HeaderInfo, HeaderMode};
pub use reader::TsvReader;
pub use record::{Row, TsvRecord, TsvRow};
pub use simd::is_simd_available;

/// Borrow up to `parts` nonempty chunks in input order, split only after LF.
/// Zero requests one chunk. Empty input yields no chunks. Long records can
/// span several target boundaries, reducing the number of chunks.
pub fn split_chunks(data: &[u8], parts: usize) -> Vec<&[u8]> {
    let mut result = Vec::new();
    let step = data.len().div_ceil(parts.max(1));
    let mut start = 0;
    while data.len() - start > step {
        let at = start + step;
        let Some(i) = memchr::memchr(10, &data[at - 1..]) else {
            break;
        };
        let end = at + i;
        result.push(&data[start..end]);
        start = end;
    }
    if start < data.len() {
        result.push(&data[start..]);
    }
    result
}
