use helixtsv::{Row, TsvReader, TsvRecord};
fn main() {
    let real = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    for (name, data) in [
        ("real", real),
        ("narrow", b"a\tb\tc\td\te\n".repeat(100000)),
        (
            "wide",
            ("abc\t".repeat(999) + "abc\n").repeat(1000).into_bytes(),
        ),
    ] {
        let mut r = TsvReader::new(data.as_slice());
        for line in data.split_inclusive(|&b| b == 10) {
            let line = line.strip_suffix(b"\n").unwrap_or(line);
            let row = r.next_row(9).unwrap().unwrap();
            let owned = TsvRecord::from_row(&row);
            assert!(row.iter().eq(line.split(|&b| b == 9)));
            assert!(owned.iter().eq(row.iter()));
            for (i, f) in row.iter().enumerate() {
                assert_eq!(row.get_bytes(i + 1), Some(f));
            }
        }
        assert!(r.next_row(9).unwrap().is_none());
        for copy in [false, true] {
            let mut times = vec![];
            for _ in 0..11 {
                let mut saved = TsvRecord::new();
                let t = std::time::Instant::now();
                let mut reader = TsvReader::new(data.as_slice());
                while let Some(row) = reader.next_row(9).unwrap() {
                    if copy {
                        saved.copy_from_row(&row);
                        std::hint::black_box(&saved);
                    } else {
                        std::hint::black_box(row.get_bytes(row.field_count()));
                    }
                }
                times.push(t.elapsed().as_nanos());
            }
            times.sort();
            println!("{name}-{copy} {}", times[5]);
        }
    }
}
