use helixtsv::{Row, TsvReader};

#[test]
fn split_buffers_match_on_both_backends() {
    let data = b"a\t\t\xff\r\n0123456789abcdef0123456789\t\nlast\trow\t";
    for size in 1..=35 {
        for fallback in [false, true] {
            let mut reader = TsvReader::with_capacity(&data[..], size);
            for line in data.split(|b| *b == b'\n') {
                let line = line.strip_suffix(b"\r").unwrap_or(line);
                let row = if fallback {
                    reader.next_row_memchr2(b'\t')
                } else {
                    reader.next_row(b'\t')
                }
                .unwrap()
                .unwrap();
                assert_eq!(row.as_line(), line);
                for (i, field) in line.split(|b| *b == b'\t').enumerate() {
                    assert_eq!(row.get_bytes(i + 1), Some(field));
                }
            }
            assert!(reader.next_row(b'\t').unwrap().is_none());
        }
    }
}
