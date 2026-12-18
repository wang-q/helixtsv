//! Project named columns in argument order.
use helixtsv::{header::Header, Row, TsvReader};
use std::io::{self, BufWriter, Read, Write};
#[test]
fn reorder_and_repeat() {
    let mut out = Vec::new();
    select(
        &b"a\tb\r\n\xff\t"[..],
        &mut out,
        &["b".into(), "a".into(), "b".into()],
    )
    .unwrap();
    assert_eq!(out, b"b\ta\tb\n\t\xff\t\n");
}
#[test]
fn missing_column() {
    for input in [&b"a\n"[..], &b"a\tb\nx"[..]] {
        assert!(select(input, io::sink(), &["b".into()]).is_err());
    }
}

fn select(input: impl Read, mut output: impl Write, names: &[String]) -> io::Result<()> {
    if names.is_empty() {
        return Err(io::Error::other("usage: select COLUMN ..."));
    }
    let mut reader = TsvReader::new(input);
    let header = Header::from_column_names(
        reader
            .read_header()?
            .ok_or_else(|| io::Error::other("missing header"))?,
        '\t',
    );
    let columns = names
        .iter()
        .map(|name| {
            header
                .column_number(name)
                .ok_or_else(|| io::Error::other(format!("unknown column {name}")))
        })
        .collect::<io::Result<Vec<_>>>()?;
    writeln!(output, "{}", names.join("\t"))?;
    let last = *columns.iter().max().unwrap();
    reader.for_each_row(9, |row| {
        if row.field_count() < last {
            return Err(io::Error::other(format!("missing column {last}")));
        }
        for (i, &col) in columns.iter().enumerate() {
            if i > 0 {
                output.write_all(b"\t")?;
            }
            output.write_all(row.get_bytes(col).unwrap())?;
        }
        output.write_all(b"\n")
    })?;
    output.flush()
}
fn main() -> io::Result<()> {
    select(
        io::stdin().lock(),
        BufWriter::new(io::stdout().lock()),
        &std::env::args().skip(1).collect::<Vec<_>>(),
    )
}
