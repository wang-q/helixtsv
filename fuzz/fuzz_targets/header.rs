#![no_main]
use helixtsv::HeaderMode::*;
use helixtsv::TsvReader;
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    for mode in [FirstLine, LinesN(2), HashLines, HashLines1] {
        let mut r = TsvReader::with_capacity(data, 7);
        r.read_header_mode(mode).unwrap();
        let offset = r.position().0 as usize;
        let mut rest = Vec::new();
        r.copy_remainder_to(&mut rest).unwrap();
        assert_eq!(rest, &data[offset..]);
    }
});
