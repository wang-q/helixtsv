use helixtsv::{header::HeaderMode::*, Row, TsvReader, TsvRecord};
use std::io::*;
#[test]
fn zero_capacity() {
    assert!(TsvReader::with_capacity(&b"x"[..], 0)
        .next_row(9)
        .unwrap()
        .is_some());
}
#[test]
fn zero_header() {
    let mut r = TsvReader::new(&b"x"[..]);
    assert!(r.read_header_mode(LinesN(0)).unwrap().is_none());
    assert!(r.next_row(9).unwrap().is_some());
}
struct Broken(ErrorKind);
impl Read for Broken {
    fn read(&mut self, _: &mut [u8]) -> Result<usize> {
        Err(self.0.into())
    }
}
#[test]
fn errors() {
    for kind in [
        ErrorKind::Other,
        ErrorKind::Interrupted,
        ErrorKind::UnexpectedEof,
    ] {
        for mode in [FirstLine, LinesN(2), HashLines, HashLines1] {
            assert_eq!(
                TsvReader::new(Broken(kind))
                    .read_header_mode(mode)
                    .err()
                    .unwrap()
                    .kind(),
                kind
            );
        }
    }
}
#[test]
fn blank() {
    let mut r = TsvReader::new(&b"\n"[..]);
    let x = r.next_row(9).unwrap().unwrap();
    assert_eq!(x.field_count(), 1);
    assert_eq!(TsvRecord::from_row(&x).get_bytes(1), Some(&[][..]));
}
#[test]
fn final_header() {
    let mut r = TsvReader::new(&b"name"[..]);
    r.read_header_mode(FirstLine).unwrap();
    assert!(r.next_row(9).unwrap().is_none());
}
struct Short<'a>(&'a [u8], usize);
impl Read for Short<'_> {
    fn read(&mut self, out: &mut [u8]) -> Result<usize> {
        let n = out.len().min(self.1);
        self.0.read(&mut out[..n])
    }
}
#[test]
fn generated_rows() {
    let mut state = 123u32;
    for n in 0..1024 {
        let mut data = Vec::new();
        for _ in 0..n % 271 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            data.push([9, 10, 255, 0, 65, 66, 67, 68][(state >> 29) as usize]);
        }
        for fallback in [false, true] {
            let mut r = TsvReader::with_capacity(Short(&data, 1 + n % 19), n % 33);
            for raw in data.split_inclusive(|b| *b == 10) {
                let line = raw.strip_suffix(b"\n").unwrap_or(raw);
                let row = if fallback {
                    r.next_row_memchr2(9)
                } else {
                    r.next_row(9)
                }
                .unwrap()
                .unwrap();
                let owned = TsvRecord::from_row(&row);
                assert_eq!(row.as_line(), line);
                let fields: Vec<_> = line.split(|b| *b == 9).collect();
                assert_eq!(row.field_count(), fields.len());
                assert_eq!(owned.iter().collect::<Vec<_>>(), fields);
                for (i, f) in fields.iter().enumerate() {
                    assert_eq!(row.get_bytes(i + 1), Some(*f));
                }
                assert_eq!(row.get_bytes(fields.len() + 1), None);
            }
            assert!(r.next_row(9).unwrap().is_none());
        }
    }
}
#[test]
fn named_field() {
    let header = helixtsv::header::Header::from_column_names(b"name\tx".to_vec(), '\t');
    let mut r = TsvReader::new(&b"abc\t2"[..]);
    assert_eq!(
        r.next_row(9)
            .unwrap()
            .unwrap()
            .get_bytes(header.column_number("name").unwrap()),
        Some(&b"abc"[..])
    );
}
#[test]
fn comments_crlf() {
    for size in 1..16 {
        let mut r = TsvReader::with_capacity(&b"\r\n#one\r\n\r\n#two\r\nx"[..], size);
        assert_eq!(
            r.read_header_mode(HashLines)
                .unwrap()
                .unwrap()
                .lines()
                .len(),
            2
        );
        assert_eq!(r.next_row(9).unwrap().unwrap().as_line(), b"x");
    }
}
#[test]
fn invalid_separator_preserves_input() {
    for sep in [10, 13] {
        for fallback in [false, true] {
            let mut r = TsvReader::new(&b"x\r\ny"[..]);
            let result = if fallback {
                r.next_row_memchr2(sep)
            } else {
                r.next_row(sep)
            };
            assert_eq!(result.err().unwrap().kind(), ErrorKind::InvalidInput);
            assert_eq!(r.position(), (0, 0));
            assert_eq!(r.next_row(9).unwrap().unwrap().as_line(), b"x");
        }
    }
}
