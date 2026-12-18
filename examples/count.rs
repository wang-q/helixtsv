//! Count physical lines, including any header, without looking up columns.
use helixtsv::TsvReader;
use std::io::{self, Read};

#[test]
fn counts_blank_and_unterminated_lines() {
    assert_eq!(count(&b"head\r\n\nlast"[..]).unwrap(), 3);
    assert_eq!(count(io::empty()).unwrap(), 0);
}

fn count(input: impl Read) -> io::Result<u64> {
    let mut reader = TsvReader::new(input);
    reader.for_each_line(|_| Ok(()))?;
    Ok(reader.position().1)
}

fn main() -> io::Result<()> {
    println!("{}", count(io::stdin().lock())?);
    Ok(())
}
