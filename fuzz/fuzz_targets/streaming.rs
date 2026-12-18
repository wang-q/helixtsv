#![no_main]
use helixtsv::TsvReader;
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    let mut r = TsvReader::with_capacity(data, 1 + data.len() % 32);
    let limit = data.len() % 17;
    for raw in data.split_inclusive(|b| *b == 10) {
        let line = raw.strip_suffix(b"\n").unwrap_or(raw);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        r.set_max_line_len(Some(limit));
        if line.len() > limit {
            let before = r.position();
            assert_eq!(
                r.next_row(9).err().unwrap().kind(),
                std::io::ErrorKind::InvalidData
            );
            assert_eq!(r.position(), before);
            r.set_max_line_len(None);
        }
        assert_eq!(r.next_row(9).unwrap().unwrap().as_line(), line);
    }
    assert!(r.next_row(9).unwrap().is_none());
});
