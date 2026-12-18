//! Keep rows whose named field exactly matches the requested value.
use helixtsv::{header::Header, Row, TsvReader};
use std::io::{self, BufWriter, Read, Write};
#[test]
fn exact_match() {
    let mut out = Vec::new();
    filter(&b"id\tv\n1\tyes!\n\xff\tyes"[..], &mut out, "v", b"yes").unwrap();
    assert_eq!(out, b"id\tv\n\xff\tyes\n");
}
#[test]
fn missing_is_not_empty() {
    let mut out = Vec::new();
    assert!(filter(&b"id\tv\n1\t\n2"[..], &mut out, "v", b"").is_err());
    assert_eq!(out, b"id\tv\n1\t\n");
}

fn filter(input: impl Read, mut output: impl Write, name: &str, value: &[u8]) -> io::Result<()> {
    let mut reader = TsvReader::new(input);
    let header = Header::from_column_names(
        reader
            .read_header()?
            .ok_or_else(|| io::Error::other("missing header"))?,
        '\t',
    );
    let col = header
        .column_number(name)
        .ok_or_else(|| io::Error::other(format!("unknown column {name}")))?;
    output.write_all(header.column_names.as_deref().unwrap())?;
    output.write_all(b"\n")?;
    reader.for_each_row(9, |row| {
        let field = row
            .get_bytes(col)
            .ok_or_else(|| io::Error::other(format!("missing column {col}")))?;
        if field == value {
            output.write_all(row.as_line())?;
            output.write_all(b"\n")?;
        }
        Ok(())
    })?;
    output.flush()
}
fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [name, value] = args.as_slice() else {
        return Err(io::Error::other("usage: filter COLUMN VALUE"));
    };
    filter(
        io::stdin().lock(),
        BufWriter::new(io::stdout().lock()),
        name,
        value.as_bytes(),
    )
}
