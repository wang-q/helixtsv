#![no_main]
use helixtsv::TsvReader;
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    let sep = if data.first() == Some(&0) { b'|' } else { 9 };
    let mut a = TsvReader::with_capacity(data, 17);
    let mut b = TsvReader::with_capacity(data, 29);
    while let Some(x) = a.next_row(sep).unwrap() {
        let y = b.next_row_memchr2(sep).unwrap().unwrap();
        assert_eq!(x.as_line(), y.as_line());
        assert!(x.iter().eq(y.iter()));
        assert!(x.iter().eq(x.as_line().split(|b| *b == sep)));
    }
    assert!(b.next_row_memchr2(sep).unwrap().is_none());
});
