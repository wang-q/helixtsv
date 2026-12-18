//! Check row widths against the first row and report the first mismatch.
use helixtsv::TsvReader;
use std::io::{self, Read};

fn check(input: impl Read) -> io::Result<(u64, usize)> {
    let mut reader = TsvReader::new(input);
    let Some(header) = reader.next_row(b'\t')? else {
        return Ok((0, 0));
    };
    let width = header.field_count();
    loop {
        let (offset, records) = reader.position();
        let Some(row) = reader.next_row(b'\t')? else {
            return Ok((records - 1, width));
        };
        let found = row.field_count();
        if found != width {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "row {} at byte {offset}: expected {width} fields, found {found}",
                    records + 1
                ),
            ));
        }
    }
}

fn main() -> io::Result<()> {
    let (rows, columns) = check(io::stdin().lock())?;
    println!("{rows} data rows, {columns} columns");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_empty_fields_and_binary_data() {
        assert_eq!(check(&b"a\tb\r\n\xff\t\r\nx\ty"[..]).unwrap(), (2, 2));
    }
    #[test]
    fn reports_row_and_byte() {
        let err = check(&b"a\tb\r\nx"[..]).unwrap_err();
        assert_eq!(
            err.to_string(),
            "row 2 at byte 5: expected 2 fields, found 1"
        );
    }
    #[test]
    fn empty_input() {
        assert_eq!(check(io::empty()).unwrap(), (0, 0));
    }
}
