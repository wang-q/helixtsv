#![no_main]
use helixtsv::TsvReader;
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    let mut r = TsvReader::with_capacity(data, 31);
    let mut lines = data.split_inclusive(|b| *b == 10);
    r.for_each_line(|line| {
        let raw = lines.next().unwrap();
        let raw = raw.strip_suffix(b"\n").unwrap_or(raw);
        assert_eq!(line, raw.strip_suffix(b"\r").unwrap_or(raw));
        Ok(())
    })
    .unwrap();
    assert!(lines.next().is_none());
});
