use helixtsv::{split_chunks, TsvReader};
use std::io::{self, ErrorKind, Read};

#[test]
fn partitions_preserve_bytes() {
    for data in [
        b"".as_slice(),
        b"\n\n\r\n\xff\tx\nend",
        b"abcdef",
        b"x\ny\n",
    ] {
        for n in [0, 1, 2, 3, 100, usize::MAX] {
            let parts = split_chunks(data, n);
            assert!(parts.len() <= n.max(1));
            assert_eq!(parts.concat(), data);
            let mut offset = 0;
            for p in parts {
                assert!(!p.is_empty());
                assert_eq!(p.as_ptr(), data[offset..].as_ptr());
                offset += p.len();
                assert!(offset == data.len() || p.ends_with(b"\n"));
            }
        }
    }
    assert_eq!(split_chunks(b"a\nb\n", 2).len(), 2);
}
#[test]
fn stream_boundaries() {
    for cap in 1..8 {
        let mut r = TsvReader::with_capacity(&b"h\n\r\nx\t\xff\nlast"[..], cap);
        r.read_header().unwrap();
        let mut out = vec![42];
        assert_eq!(
            r.read_chunk(&mut out, 0).unwrap_err().kind(),
            ErrorKind::InvalidInput
        );
        assert_eq!(out, [42]);
        assert_eq!(r.read_chunk(&mut out, 3).unwrap(), 6);
        assert_eq!(out, b"\r\nx\t\xff\n");
        assert_eq!(r.position(), (8, 3));
        assert_eq!(r.read_chunk(&mut out, 10).unwrap(), 4);
        assert_eq!(out, b"last");
        assert_eq!(r.position(), (12, 4));
        assert_eq!(r.read_chunk(&mut out, 1).unwrap(), 0);
        assert!(out.is_empty());
    }
}
#[test]
fn limit_retry() {
    let mut r = TsvReader::with_capacity(&b"a\nlong\r\n"[..], 1);
    let mut buf = vec![];
    r.set_max_line_len(Some(1));
    assert_eq!(
        r.read_chunk(&mut buf, 10).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(buf, b"a\n");
    assert_eq!(r.position(), (2, 1));
    r.set_max_line_len(None);
    r.read_chunk(&mut buf, 10).unwrap();
    assert_eq!(buf, b"long\r\n");
}
#[test]
fn transient_failure() {
    struct Source(u8);
    impl Read for Source {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.0 += 1;
            let data: &[u8] = match self.0 {
                1 => b"a\nb",
                2 => return Err(ErrorKind::WouldBlock.into()),
                3 => b"c\n",
                _ => b"",
            };
            b[..data.len()].copy_from_slice(data);
            Ok(data.len())
        }
    }
    let mut r = TsvReader::new(Source(0));
    let mut buf = vec![];
    assert_eq!(
        r.read_chunk(&mut buf, 9).unwrap_err().kind(),
        ErrorKind::WouldBlock
    );
    assert_eq!(buf, b"a\n");
    assert_eq!(r.position(), (2, 1));
    r.read_chunk(&mut buf, 9).unwrap();
    assert_eq!(buf, b"bc\n");
}

#[test]
fn long_record_is_never_split() {
    let mut bytes = vec![255; 200000];
    bytes.extend_from_slice(b"\r\ntail");
    let parts = split_chunks(&bytes, 128);
    assert_eq!(parts.len(), 2);
    let mut reader = TsvReader::with_capacity(bytes.as_slice(), 3);
    let mut buf = Vec::new();
    assert_eq!(reader.read_chunk(&mut buf, 64).unwrap(), 200002);
    assert_eq!(buf, parts[0]);
    assert_eq!(reader.next_row(9).unwrap().unwrap().as_line(), b"tail");
    assert_eq!(reader.position(), (200006, 2));
}

#[test]
fn differential_chunks() {
    let mut seed = 17u32;
    for case in 0..4096 {
        let bytes: Vec<_> = (0..case % 257)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                match seed >> 28 {
                    0 => 10,
                    1 => 13,
                    _ => (seed >> 8) as u8,
                }
            })
            .collect();
        let target = 1 + case % 67;
        let mut reader = TsvReader::with_capacity(bytes.as_slice(), 1 + case % 31);
        let mut buf = vec![];
        let mut lines = bytes.split_inclusive(|&c| c == 10);
        let mut pos = (0, 0);
        loop {
            let mut expected = vec![];
            while expected.len() < target {
                let Some(line) = lines.next() else { break };
                expected.extend_from_slice(line);
                pos.0 += line.len() as u64;
                pos.1 += 1;
            }
            assert_eq!(reader.read_chunk(&mut buf, target).unwrap(), expected.len());
            assert_eq!(buf, expected, "case {case}");
            assert_eq!(reader.position(), pos);
            if buf.is_empty() {
                break;
            }
        }
        assert_eq!(reader.read_chunk(&mut buf, target).unwrap(), 0);
        assert_eq!(split_chunks(&bytes, case % 37).concat(), bytes);
    }
}

#[test]
fn buffered_prefix_before_limit_error() {
    let mut r = TsvReader::new(&b"a\nb\r\n\nlong\nend"[..]);
    r.set_max_line_len(Some(1));
    let mut buf = Vec::new();
    assert_eq!(
        r.read_chunk(&mut buf, 100).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(buf, b"a\nb\r\n\n");
    assert_eq!(r.position(), (6, 3));
    r.set_max_line_len(None);
    assert_eq!(r.read_chunk(&mut buf, 1).unwrap(), 5);
    assert_eq!(buf, b"long\n");
    assert_eq!(r.position(), (11, 4));
}

#[test]
fn exact_limit_after_batched_lines() {
    for cap in [1, 4, 8, 16, 64] {
        for target in 1..=16 {
            let mut r = TsvReader::with_capacity(&b"\n\na\n1234\r\n12345\n"[..], cap);
            r.set_max_line_len(Some(4));
            let mut buf = vec![];
            let mut got = vec![];
            loop {
                let result = r.read_chunk(&mut buf, target);
                got.extend_from_slice(&buf);
                match result {
                    Err(e) => {
                        assert_eq!(e.kind(), ErrorKind::InvalidData);
                        break;
                    }
                    Ok(n) => assert!(n > 0),
                }
            }
            assert_eq!(got, b"\n\na\n1234\r\n");
            assert_eq!(r.position(), (10, 4));
            r.set_max_line_len(Some(5));
            assert_eq!(r.read_chunk(&mut buf, target).unwrap(), 6);
            assert_eq!(buf, b"12345\n");
            assert_eq!(r.position(), (16, 5));
        }
    }
}

#[test]
fn switch_between_header_chunks_rows_and_raw_output() {
    let input = b"id\tvalue\r\n\n1\t\xff\r\n2\t\n3\tq\r\n4\ttail";
    for capacity in 1..=input.len() + 1 {
        for auto in [true, false] {
            let mut reader = TsvReader::with_capacity(input.as_slice(), capacity);
            assert_eq!(reader.read_header().unwrap().unwrap(), b"id\tvalue");
            assert_eq!(reader.position(), (10, 1));
            let mut buf = Vec::new();
            assert_eq!(reader.read_chunk(&mut buf, 2).unwrap(), 6);
            assert_eq!(buf, b"\n1\t\xff\r\n");
            assert_eq!(reader.position(), (16, 3));
            let row = if auto {
                reader.next_row(9)
            } else {
                reader.next_row_memchr2(9)
            }
            .unwrap()
            .unwrap();
            assert_eq!(row.as_line(), b"2\t");
            assert_eq!(row.field_count(), 2);
            assert_eq!(reader.position(), (19, 4));
            assert_eq!(reader.read_chunk(&mut buf, 5).unwrap(), 5);
            assert_eq!(buf, b"3\tq\r\n");
            assert_eq!(reader.position(), (24, 5));
            let mut tail = Vec::new();
            assert_eq!(reader.copy_remainder_to(&mut tail).unwrap(), 6);
            assert_eq!(tail, b"4\ttail");
            assert_eq!(reader.position(), (input.len() as u64, 5));
            assert_eq!(reader.read_chunk(&mut buf, 1).unwrap(), 0);
            assert!(reader.next_row(9).unwrap().is_none());
        }
    }
}

#[test]
fn repeated_interruptions_at_every_byte_boundary() {
    struct Short<'a> {
        remaining: &'a [u8],
        interruptions: u8,
    }
    impl Read for Short<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.interruptions > 0 {
                self.interruptions -= 1;
                return Err(ErrorKind::Interrupted.into());
            }
            let Some((&byte, rest)) = self.remaining.split_first() else {
                return Ok(0);
            };
            buf[0] = byte;
            self.remaining = rest;
            self.interruptions = 2;
            Ok(1)
        }
    }

    let data = b"\r\n\xff\t\r\n\nnext\nlast";
    for target in 1..=data.len() + 1 {
        let mut reader = TsvReader::with_capacity(
            Short {
                remaining: data,
                interruptions: 2,
            },
            1,
        );
        let mut received = Vec::new();
        let mut block = Vec::new();
        let mut errors = 0;
        loop {
            let result = reader.read_chunk(&mut block, target);
            received.extend_from_slice(&block);
            assert_eq!(received, data[..received.len()]);
            let rows = received.split_inclusive(|&b| b == 10).count();
            assert_eq!(reader.position(), (received.len() as u64, rows as u64));
            match result {
                Ok(0) => break,
                Ok(n) => assert_eq!(n, block.len()),
                Err(e) => {
                    assert_eq!(e.kind(), ErrorKind::Interrupted);
                    assert!(block.is_empty() || block.ends_with(b"\n"));
                    errors += 1;
                    assert!(errors <= 2 * (data.len() + 1));
                }
            }
        }
        assert_eq!(errors, 2 * (data.len() + 1));
        assert_eq!(received, data);
    }
}
