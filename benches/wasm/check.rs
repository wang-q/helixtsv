use helixtsv::{Row, TsvReader};
#[no_mangle]
pub fn check(simd: bool) {
    assert_eq!(helixtsv::simd::is_simd_available(), simd);
    for n in 0..65 {
        let mut data = vec![255; n];
        data.extend_from_slice(b"|a||b\r\nlast|");
        for size in [1, 15, 16, 17, 128] {
            let mut a = TsvReader::with_capacity(&data[..], size);
            let mut b = TsvReader::with_capacity(&data[..], size);
            for _ in 0..2 {
                let x = a.next_row(b'|').unwrap().unwrap();
                let y = b.next_row_memchr2(b'|').unwrap().unwrap();
                assert_eq!(x.line, y.line);
                assert_eq!(x.ends, y.ends);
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
            for i in 1..=row.ends.len() {
                std::hint::black_box(row.get_bytes(i).unwrap());
                n += 1;
            }
        }
        n
    })
}
