use helixtsv::{HeaderMode, Row, TsvReader};
use std::io::{self, Read};

#[test]
fn mixed_backends() {
    let mut seed = 0x9bcd1234u32;
    for case in 0..8192 {
        let mut rand = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as u8
        };
        let sep = [0, 9, 44, 124, 255][case % 5];
        let input: Vec<_> = (0..case % 513)
            .map(|_| match rand() % 12 {
                0 => 10,
                1 => 13,
                2 => sep,
                _ => rand(),
            })
            .collect();
        let mut r = TsvReader::with_capacity(input.as_slice(), case % 67);
        let mut offset = 0;
        for (i, raw) in input.split_inclusive(|b| *b == 10).enumerate() {
            assert_eq!(r.position(), (offset, i as u64));
            offset += raw.len() as u64;
            let line = raw.strip_suffix(b"\n").unwrap_or(raw);
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            let row = if rand() % 2 == 0 {
                r.next_row(sep)
            } else {
                r.next_row_memchr2(sep)
            }
            .unwrap()
            .unwrap();
            assert_eq!(row.as_line(), line, "case {case}");
            assert!(row.iter().eq(line.split(|b| *b == sep)));
            for (j, f) in row.iter().enumerate() {
                assert_eq!(row.get_bytes(j + 1), Some(f));
                assert_eq!(&line[row.field_range(j + 1).unwrap()], f);
            }
        }
        assert!(r.next_row(sep).unwrap().is_none());
        assert_eq!(r.position().0, input.len() as u64);
    }
}

struct Interrupt<'a> {
    bytes: &'a [u8],
    before: Option<usize>,
}
impl Read for Interrupt<'_> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if let Some(n) = self.before {
            if n == 0 {
                self.before = None;
                return Err(io::ErrorKind::Interrupted.into());
            }
            let len = n.min(out.len());
            let read = self.bytes.read(&mut out[..len])?;
            self.before = Some(n - read);
            Ok(read)
        } else {
            self.bytes.read(out)
        }
    }
}
#[test]
fn retry_at_every_byte() {
    let data = b"a\t\tb\r\n\n1234567890123456789\tlast";
    for n in 0..=data.len() {
        for cap in [1, 7, 16, 128] {
            let mut r = TsvReader::with_capacity(
                Interrupt {
                    bytes: data,
                    before: Some(n),
                },
                cap,
            );
            let mut failed = false;
            let mut got = vec![];
            loop {
                let result = if failed {
                    r.next_row_memchr2(9)
                } else {
                    r.next_row(9)
                };
                match result {
                    Ok(Some(x)) => got.push(x.as_line().to_vec()),
                    Ok(None) => break,
                    Err(e) => {
                        assert!(!failed);
                        assert_eq!(e.kind(), io::ErrorKind::Interrupted);
                        failed = true;
                    }
                }
            }
            assert!(failed);
            assert_eq!(
                got,
                [
                    b"a\t\tb".to_vec(),
                    vec![],
                    b"1234567890123456789\tlast".to_vec()
                ]
            );
            assert_eq!(r.position(), (data.len() as u64, 3));
        }
    }
}
#[test]
fn mixed_header_legacy_and_copy() {
    for cap in 1..35 {
        let mut r = TsvReader::with_capacity(&b"#c\r\na\tb\nx\ty\nz\r\nend"[..], cap);
        r.read_header_mode(HeaderMode::HashLines1).unwrap();
        assert_eq!(
            r.next_row_memchr2(9).unwrap().unwrap().get_bytes(2),
            Some(&b"y"[..])
        );
        r.for_each_line_legacy(|x| {
            assert_eq!(x, b"z");
            Err(io::ErrorKind::Interrupted.into())
        })
        .unwrap_err();
        let mut rest = vec![];
        r.copy_remainder_to(&mut rest).unwrap();
        assert_eq!(rest, b"end");
        assert_eq!(r.position(), (18, 4));
    }
}
#[test]
fn legacy_final_cr_and_short_input() {
    let mut r = TsvReader::with_capacity(&b"abc\r"[..], 1);
    let mut lines = vec![];
    r.for_each_line_legacy(|x| {
        lines.push(x.to_vec());
        Ok(())
    })
    .unwrap();
    assert_eq!(lines, [b"abc"]);
    assert_eq!(r.position(), (4, 1));
}
#[test]
fn debug_binary_record() {
    let mut rec = helixtsv::TsvRecord::new();
    rec.parse_line(b"a\t\xff", 9);
    assert!(format!("{rec:?}").contains('�'));
}
