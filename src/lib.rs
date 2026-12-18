#![doc = include_str!("../README.md")]
pub mod header;
pub mod reader;
pub mod record;
mod simd;
pub use header::{HeaderInfo, HeaderMode};
pub use reader::TsvReader;
pub use record::{Row, TsvRecord, TsvRow};
pub use simd::is_simd_available;
