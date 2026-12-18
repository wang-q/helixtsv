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
#[test]
fn long_rows_and_short_reads() {
    for (size, chunk) in [(1024, 1), (65536, 16), (1048576, 128), (16777216, 4096)] {
        for dense in [false, true] {
            let mut line = vec![b'a'; size];
            if dense {
                for b in line.iter_mut().step_by(32) {
                    *b = 9;
                }
            }
            let mut data = b"first\n".to_vec();
            data.extend(&line);
            data.extend(b"\r\nlast");
            for fallback in [false, true] {
                struct Short<'a>(&'a [u8], usize);
                impl std::io::Read for Short<'_> {
                    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
                        let n = out.len().min(self.1);
                        self.0.read(&mut out[..n])
                    }
                }
                let mut reader = TsvReader::with_capacity(Short(&data, chunk), 3);
                for expected in [b"first".as_slice(), &line, b"last"] {
                    let row = if fallback {
                        reader.next_row_memchr2(9)
                    } else {
                        reader.next_row(9)
                    }
                    .unwrap()
                    .unwrap();
                    assert_eq!(row.as_line(), expected);
                    assert!(row.iter().eq(expected.split(|b| *b == 9)));
                }
            }
        }
    }
}
