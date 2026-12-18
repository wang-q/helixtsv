#![no_main]
use helixtsv::TsvReader;
use helixtsv::{Row, TsvRecord};
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    let mut r = TsvReader::with_capacity(data, 33);
    let mut saved = TsvRecord::new();
    while let Some(row) = r.next_row(9).unwrap() {
        saved.copy_from_row(&row);
        assert_eq!(saved.len(), row.field_count());
        for (i, f) in row.iter().enumerate() {
            assert_eq!(saved.get_bytes(i + 1), Some(f));
            assert_eq!(&row.as_line()[row.field_range(i + 1).unwrap()], f);
        }
    }
});
