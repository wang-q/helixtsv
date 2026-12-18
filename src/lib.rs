#![doc = include_str!("../README.md")]
pub mod header;
pub mod reader;
pub mod record;
pub mod simd;
pub use reader::TsvReader;
pub use record::{Row, TsvRecord, TsvRow};
