use helixtsv::{HeaderMode, TsvReader};
#[test]
fn positions() {
    for cap in 1..16 {
        for fallback in [false, true] {
            let mut r = TsvReader::with_capacity(&b"#x\r\n\na\t\tb\r\nlast"[..], cap);
            r.read_header_mode(HeaderMode::HashLines).unwrap();
            assert_eq!(r.position(), (5, 2));
            let row = if fallback {
                r.next_row_memchr2(9)
            } else {
                r.next_row(9)
            }
            .unwrap()
            .unwrap();
            assert_eq!(row.field_range(2), Some(2..2));
            assert_eq!(row.field_range(3), Some(3..4));
            assert_eq!(row.field_range(0), None);
            assert_eq!(row.field_range(4), None);
            assert_eq!(r.position(), (11, 3));
            r.copy_remainder_to(&mut Vec::new()).unwrap();
            assert_eq!(r.position(), (15, 3));
        }
    }
}
#[test]
fn limits() {
    for cap in 1..12 {
        for fallback in [false, true] {
            let mut r = TsvReader::with_capacity(&b"abc\r\n\t\t\t\t\n"[..], cap);
            r.set_max_line_len(Some(3));
            for good in [true, false] {
                let result = if fallback {
                    r.next_row_memchr2(9)
                } else {
                    r.next_row(9)
                };
                if good {
                    assert_eq!(result.unwrap().unwrap().as_line(), b"abc");
                } else {
                    assert_eq!(
                        result.err().unwrap().kind(),
                        std::io::ErrorKind::InvalidData
                    );
                }
            }
            assert_eq!(r.position(), (5, 1));
            r.set_max_line_len(None);
            assert_eq!(r.next_row(9).unwrap().unwrap().field_count(), 5);
        }
    }
}

#[test]
fn zero_limit_and_final_line() {
    for fallback in [false, true] {
        let mut reader = TsvReader::with_capacity(&b"\r\nx"[..], 1);
        reader.set_max_line_len(Some(0));
        assert_eq!(reader.read_header().unwrap().unwrap(), b"");
        let result = if fallback {
            reader.next_row_memchr2(9)
        } else {
            reader.next_row(9)
        };
        assert_eq!(
            result.err().unwrap().kind(),
            std::io::ErrorKind::InvalidData
        );
        assert_eq!(reader.position(), (2, 1));
        reader.set_max_line_len(Some(1));
        assert_eq!(reader.read_header().unwrap().unwrap(), b"x");
        assert_eq!(reader.position(), (3, 2));
    }
}
#[test]
fn legacy_positions() {
    let mut reader = TsvReader::with_capacity(&b"1\n22\r\n333"[..], 1);
    reader.set_max_line_len(Some(2));
    assert_eq!(
        reader.for_each_line_legacy(|_| Ok(())).unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
    assert_eq!(reader.position(), (6, 2));
    reader.set_max_line_len(None);
    reader.for_each_line_legacy(|_| Ok(())).unwrap();
    assert_eq!(reader.position(), (9, 3));
}
