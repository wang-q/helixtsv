#![no_main]
use helixtsv::{split_chunks, TsvReader};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let [cap, size, limit, data @ ..] = input else {
        return;
    };
    let parts = split_chunks(data, *size as usize);
    assert!(parts.len() <= usize::from(*size).max(1));
    assert!(parts.iter().all(|p| !p.is_empty()));
    assert!(parts.iter().rev().skip(1).all(|p| p.ends_with(b"\n")));
    assert_eq!(parts.concat(), data);
    let mut r = TsvReader::with_capacity(data, usize::from(*cap));
    r.set_max_line_len(Some(usize::from(*limit)));
    let mut buf = vec![];
    let mut offset = 0;
    let mut records = 0;
    let mut retried = false;
    loop {
        let result = r.read_chunk(&mut buf, 1 + usize::from(*size));
        assert_eq!(&data[offset..offset + buf.len()], buf);
        offset += buf.len();
        assert!(offset == data.len() || offset == 0 || data[offset - 1] == 10);
        records += buf.split_inclusive(|&b| b == 10).count();
        assert_eq!(r.position(), (offset as u64, records as u64));
        match result {
            Ok(0) => break,
            Ok(n) => assert_eq!(n, buf.len()),
            Err(e) => {
                assert!(!retried);
                assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
                retried = true;
                r.set_max_line_len(None);
            }
        }
    }
    assert_eq!(offset, data.len());
});
