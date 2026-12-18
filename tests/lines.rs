use helixtsv::{Row, TsvReader, TsvRecord};
use std::io::{Error, ErrorKind};
#[test]
fn compare_line_readers() {
    for n in 0..65 {
        let mut data = vec![b'a'; n];
        data.extend_from_slice(b"\r\n\n\xff\0\nlast\r");
        for size in [1, 2, 7, 15, 16, 17, 31, 32, 33, 128] {
            for legacy in [true, false] {
                let mut r = TsvReader::with_capacity(&data[..], size);
                let mut got = Vec::new();
                let collect = |x: &[u8]| {
                    got.push(x.to_vec());
                    Ok(())
                };
                if legacy {
                    r.for_each_line_legacy(collect)
                } else {
                    r.for_each_line(collect)
                }
                .unwrap();
                assert_eq!(got, [vec![b'a'; n], vec![], vec![255, 0], b"last".to_vec()]);
            }
        }
    }
}
#[test]
fn callback_failures() {
    for kind in [ErrorKind::Interrupted, ErrorKind::BrokenPipe] {
        for op in 0..3 {
            let mut r = TsvReader::new(&b"ab\ncd"[..]);
            let res = match op {
                0 => r.for_each_line_legacy(|_| Err(Error::from(kind))),
                1 => r.for_each_line(|_| Err(Error::from(kind))),
                _ => r.for_each_row(9, |_| Err(Error::from(kind))),
            };
            assert_eq!(res.unwrap_err().kind(), kind);
        }
    }
}
#[test]
fn binary_remainder() {
    for size in 1..16 {
        let mut r = TsvReader::with_capacity(&b"a\r\nb\r\n\xff\0"[..], size);
        r.read_header().unwrap();
        let mut out = vec![];
        assert_eq!(r.copy_remainder_to(&mut out).unwrap(), 5);
        assert_eq!(out, b"b\r\n\xff\0");
        assert_eq!(r.copy_remainder_to(&mut out).unwrap(), 0);
    }
}
#[test]
fn retain_record() {
    let mut r = TsvReader::with_capacity(&b"\xef\xbb\xbfA\t\xff\nnew\n"[..], 2);
    let first = TsvRecord::from_row(&r.next_row(9).unwrap().unwrap());
    r.next_row(9).unwrap();
    assert_eq!(first.as_line(), b"\xef\xbb\xbfA\t\xff");
    assert_eq!(first.get_str(1), Some("\u{feff}A"));
    assert_eq!(first.get_str(2), None);
}
#[test]
fn all_byte_values() {
    let data: Vec<_> = (0..=255).collect();
    for sep in [0, 9, 44, 124, 255] {
        for backend in [false, true] {
            let mut r = TsvReader::with_capacity(&data[..], 13);
            for line in data.split(|b| *b == 10) {
                let x = if backend {
                    r.next_row(sep)
                } else {
                    r.next_row_memchr2(sep)
                }
                .unwrap()
                .unwrap();
                assert_eq!(x.as_line(), line);
                for (i, f) in line.split(|b| *b == sep).enumerate() {
                    assert_eq!(x.get_bytes(i + 1), Some(f));
                }
            }
        }
    }
}
#[test]
fn backend_selection() {
    assert_eq!(
        helixtsv::is_simd_available(),
        cfg!(any(
            target_arch = "x86_64",
            target_arch = "aarch64",
            all(target_arch = "wasm32", target_feature = "simd128")
        ))
    );
}

#[test]
fn resume_raw_copy_after_partial_write() {
    for capacity in [2, 32] {
        let mut reader = helixtsv::TsvReader::with_capacity(&b"h\nabcdef"[..], capacity);
        reader.read_header().unwrap();
        let mut first = [0; 3];
        let error = reader.copy_remainder_to(&mut &mut first[..]).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::WriteZero);
        assert_eq!(&first, b"abc");
        assert_eq!(reader.position(), (5, 1));
        let mut rest = Vec::new();
        assert_eq!(reader.copy_remainder_to(&mut rest).unwrap(), 3);
        assert_eq!(rest, b"def");
        assert_eq!(reader.position(), (8, 1));
    }
}

#[test]
fn resume_after_failure_beyond_first_copy_block() {
    let data: Vec<_> = (0..25000).map(|i| (i % 251) as u8).collect();
    let mut reader = helixtsv::TsvReader::with_capacity(data.as_slice(), 8192);
    let mut out = vec![0; 8201];
    assert_eq!(
        reader
            .copy_remainder_to(&mut out.as_mut_slice())
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::WriteZero
    );
    assert_eq!(reader.position(), (8201, 0));
    assert_eq!(reader.copy_remainder_to(&mut out).unwrap(), 16799);
    assert_eq!(out, data);
}

#[test]
fn append_remaining_bytes_after_read_error() {
    struct FailsOnce(u8);
    impl std::io::Read for FailsOnce {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.0 += 1;
            let data: &[u8] = match self.0 {
                1 => b"h\nab",
                2 => b"cd",
                3 => return Err(std::io::ErrorKind::WouldBlock.into()),
                4 => b"ef",
                _ => return Ok(0),
            };
            buf[..data.len()].copy_from_slice(data);
            Ok(data.len())
        }
    }
    let mut r = helixtsv::TsvReader::new(FailsOnce(0));
    r.read_header().unwrap();
    let mut v = b"prefix".to_vec();
    assert_eq!(
        r.append_remainder_to(&mut v).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(r.position(), (6, 1));
    assert_eq!(r.append_remainder_to(&mut v).unwrap(), 2);
    assert_eq!(v, b"prefixabcdef");
    assert_eq!(r.append_remainder_to(&mut v).unwrap(), 0);
}

#[test]
fn raw_copy_retries_interrupted_io_and_retains_unwritten_bytes() {
    struct Source(u8);
    impl std::io::Read for Source {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.0 += 1;
            match self.0 {
                1 => Err(ErrorKind::Interrupted.into()),
                2 => {
                    buf[..3].copy_from_slice(b"abc");
                    Ok(3)
                }
                3 => Err(ErrorKind::WouldBlock.into()),
                _ => Ok(0),
            }
        }
    }
    struct Sink(bool);
    impl std::io::Write for Sink {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            if std::mem::take(&mut self.0) {
                Err(ErrorKind::Interrupted.into())
            } else {
                Err(ErrorKind::BrokenPipe.into())
            }
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut r = TsvReader::new(Source(0));
    assert_eq!(
        r.copy_remainder_to(&mut Sink(true)).unwrap_err().kind(),
        ErrorKind::BrokenPipe
    );
    assert_eq!(r.position(), (0, 0));
    let mut out = vec![];
    assert_eq!(
        r.copy_remainder_to(&mut out).unwrap_err().kind(),
        ErrorKind::WouldBlock
    );
    assert_eq!(r.position(), (3, 0));
    assert_eq!(r.copy_remainder_to(&mut out).unwrap(), 0);
    assert_eq!(out, b"abc");
}

#[test]
fn blank_after_comment_depends_on_header_mode() {
    use helixtsv::{header::Header, HeaderMode};
    let data = b"\r\n#note\r\n\r\nname\n";
    for cap in 1..=data.len() {
        for mode in [HeaderMode::HashLines, HeaderMode::HashLines1] {
            let mut reader = TsvReader::with_capacity(data.as_slice(), cap);
            let info = reader.read_header_mode(mode).unwrap().unwrap();
            assert_eq!(info.lines(), &[b"#note".to_vec()]);
            let header = Header::from_info(info, '\t');
            let named = matches!(mode, HeaderMode::HashLines1);
            assert_eq!(header.has_column_names(), named);
            assert_eq!(header.column_count(), named.then_some(0));
            assert_eq!(reader.position(), (11, 3));
            assert_eq!(reader.next_row(9).unwrap().unwrap().as_line(), b"name");
        }
    }
}
