use helixtsv::{Row, TsvReader, TsvRecord};
#[test]
fn reuse_growing_and_shrinking() {
    let mut rec = TsvRecord::with_capacity(1, 1);
    for n in [1, 16, 4096, 2, 0, 1] {
        let bytes = vec![9; n];
        rec.parse_line(&bytes, 9);
        assert_eq!(rec.len(), n + 1);
        assert!(rec.iter().all(|x| x.is_empty()));
        rec.clear();
        assert!(rec.is_empty());
    }
}
#[test]
fn quotes_are_bytes() {
    let mut r = TsvReader::new(&b"\"a\tb\"\n"[..]);
    let x = r.next_row(9).unwrap().unwrap();
    assert_eq!(x.get_str(1), Some("\"a"));
    assert_eq!(x.get_str(2), Some("b\""));
    assert_eq!(x.get_bytes(usize::MAX), None);
}
#[test]
fn final_cr_and_repeated_eof() {
    for fallback in [false, true] {
        let mut r = TsvReader::new(&b"x\ty\r"[..]);
        let mut next = || {
            if fallback {
                r.next_row_memchr2(9)
            } else {
                r.next_row(9)
            }
            .unwrap()
            .map(|x| TsvRecord::from_row(&x))
        };
        assert_eq!(next().unwrap().as_line(), b"x\ty");
        assert!(next().is_none());
        assert!(next().is_none());
    }
}
#[test]
fn delimiter_every_lane() {
    for i in 0..64 {
        let mut data = [b'a'; 128];
        data[i] = 9;
        data[64 + i] = 10;
        let mut reader = TsvReader::new(&data[..]);
        let x = reader.next_row(9).unwrap().unwrap();
        assert_eq!(x.get_bytes(1), Some(&data[..i]));
        assert_eq!(x.get_bytes(2), Some(&data[i + 1..64 + i]));
    }
}
