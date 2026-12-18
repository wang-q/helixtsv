use helixtsv::{split_chunks, Row, TsvReader};

#[test]
fn short_binary_inputs_match_physical_lines() {
    for len in 0..=6 {
        for mut code in 0..4usize.pow(len) {
            let data: Vec<_> = (0..len)
                .map(|_| {
                    let byte = b"\r\n\t\xff"[code % 4];
                    code /= 4;
                    byte
                })
                .collect();
            for cap in [1, 3, 8] {
                let mut auto = TsvReader::with_capacity(data.as_slice(), cap);
                let mut fallback = TsvReader::with_capacity(data.as_slice(), cap);
                let mut chunk = TsvReader::with_capacity(data.as_slice(), cap);
                let mut buf = vec![];
                let mut offset = 0;
                for (i, raw) in data.split_inclusive(|&b| b == 10).enumerate() {
                    let line = raw.strip_suffix(b"\n").unwrap_or(raw);
                    let line = line.strip_suffix(b"\r").unwrap_or(line);
                    let a = auto.next_row(9).unwrap().unwrap();
                    let b = fallback.next_row_memchr2(9).unwrap().unwrap();
                    for row in [a, b] {
                        assert_eq!(row.as_line(), line, "{data:?}, {cap}");
                        assert!(row.iter().eq(line.split(|&v| v == 9)));
                        assert_eq!(row.get_bytes(row.field_count() + 1), None);
                    }
                    assert_eq!(chunk.read_chunk(&mut buf, 1).unwrap(), raw.len());
                    assert_eq!(buf, raw);
                    offset += raw.len();
                    for pos in [auto.position(), fallback.position(), chunk.position()] {
                        assert_eq!(pos, (offset as u64, i as u64 + 1));
                    }
                }
                assert!(auto.next_row(9).unwrap().is_none());
                assert!(fallback.next_row_memchr2(9).unwrap().is_none());
                assert_eq!(chunk.read_chunk(&mut buf, 1).unwrap(), 0);
                let parts = split_chunks(&data, cap);
                assert!(parts.iter().rev().skip(1).all(|p| p.ends_with(b"\n")));
                assert_eq!(parts.concat(), data);
            }
        }
    }
}
