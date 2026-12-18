//! Strip the first line and preserve every remaining byte.
use helixtsv::TsvReader;
use std::io::{self, Read, Write};

#[test]
fn preserves_buffered_binary_tail() {
    let mut out = Vec::new();
    strip(&b"a\tb\r\n\xff\t\r\nlast"[..], &mut out).unwrap();
    assert_eq!(out, b"\xff\t\r\nlast");
}
#[test]
fn header_only() {
    let mut out = Vec::new();
    strip(&b"header"[..], &mut out).unwrap();
    assert!(out.is_empty());
}

fn strip(input: impl Read, mut output: impl Write) -> io::Result<()> {
    let mut reader = TsvReader::new(input);
    reader.read_header()?;
    reader.copy_remainder_to(&mut output)?;
    output.flush()
}
fn main() -> io::Result<()> {
    strip(io::stdin().lock(), io::stdout().lock())
}
