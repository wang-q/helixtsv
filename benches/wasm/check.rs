use helixtsv::{Row, TsvReader};
#[no_mangle]
pub fn check(simd: bool) {
    assert_eq!(helixtsv::is_simd_available(), simd);
    check_chunks();
    for n in 0..65 {
        let mut data = vec![255; n];
        data.extend_from_slice(b"|a||b\r\nlast|");
        for size in [1, 15, 16, 17, 128] {
            let mut a = TsvReader::with_capacity(&data[..], size);
            let mut b = TsvReader::with_capacity(&data[..], size);
            for _ in 0..2 {
                let x = a.next_row(b'|').unwrap().unwrap();
                let y = b.next_row_memchr2(b'|').unwrap().unwrap();
                assert_eq!(x.as_line(), y.as_line());
                assert_eq!(x.field_count(), y.field_count());
                for i in 1..=x.field_count() {
                    assert_eq!(x.get_bytes(i), y.get_bytes(i));
                }
            }
            assert!(a.next_row(b'|').unwrap().is_none());
        }
    }
}
thread_local! {static DATA:std::cell::RefCell<Vec<u8>>=const{std::cell::RefCell::new(Vec::new())};}
#[no_mangle]
pub fn prepare(cols: usize) -> usize {
    DATA.with_borrow_mut(|v| {
        v.clear();
        for i in 0..10000 {
            for j in 0..cols {
                v.extend(format!("row{i}_col{j}").bytes());
                v.push(if j + 1 == cols { 10 } else { 9 });
            }
        }
        v.len()
    })
}
#[no_mangle]
pub fn scan(auto: bool) -> usize {
    DATA.with_borrow(|v| {
        let mut r = TsvReader::new(&v[..]);
        let mut n = 0;
        while let Some(row) = if auto {
            r.next_row(9)
        } else {
            r.next_row_memchr2(9)
        }
        .unwrap()
        {
            for i in 1..=row.field_count() {
                std::hint::black_box(row.get_bytes(i).unwrap());
                n += 1;
            }
        }
        n
    })
}

fn check_chunks() {
    for width in [15, 16, 17, 31, 32, 33, 63, 64, 65] {
        let mut bytes = b"h\n\n".to_vec();
        bytes.resize(3 + width, 0xff);
        bytes.extend_from_slice(b"\r\nx\t\nend");
        let parts = helixtsv::split_chunks(&bytes, 4);
        assert_eq!(parts.concat(), bytes);
        assert!(parts.iter().rev().skip(1).all(|p| p.ends_with(b"\n")));
        for cap in [1, width + 4, bytes.len()] {
            let mut reader = TsvReader::with_capacity(bytes.as_slice(), cap);
            assert_eq!(reader.read_header().unwrap().unwrap(), b"h");
            reader.set_max_line_len(Some(width - 1));
            let mut out = Vec::new();
            let err = reader.read_chunk(&mut out, width).unwrap_err();
            assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
            assert_eq!(out, b"\n");
            assert_eq!(reader.position(), (3, 2));
            reader.set_max_line_len(Some(width));
            assert_eq!(reader.read_chunk(&mut out, width).unwrap(), width + 2);
            assert_eq!(out, bytes[3..width + 5]);
            assert_eq!(reader.position(), ((width + 5) as u64, 3));
            let row = reader.next_row(b'\t').unwrap().unwrap();
            assert_eq!(row.get_bytes(2), Some(&b""[..]));
            assert_eq!(reader.read_chunk(&mut out, 8).unwrap(), 3);
            assert_eq!(out, b"end");
            assert_eq!(reader.read_chunk(&mut out, 8).unwrap(), 0);
            assert_eq!(reader.position(), (bytes.len() as u64, 5));
        }
    }
}

#[test]
fn chunk_contract() {
    check_chunks();
}
