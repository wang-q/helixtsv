fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut growth = 0;
    let retained;
    let mut peak = 0;
    macro_rules! run {
        ($ty:ty) => {{
            let mut offsets = Vec::<$ty>::new();
            for i in 0..100 {
                offsets.clear();
                let len = if i % 10 == 0 { 1048577 } else { 10 };
                for j in 0..len {
                    growth += usize::from(offsets.len() == offsets.capacity());
                    offsets.push(j as $ty);
                }
                std::hint::black_box(&offsets);
                peak = peak.max(offsets.capacity() * size_of::<$ty>());
                if args[2] == "shrink" && len == 10 {
                    offsets.shrink_to(1024);
                }
            }
            retained = offsets.capacity() * size_of::<$ty>();
        }};
    }
    match args[1].as_str() {
        "32" => run!(u32),
        "native" => run!(usize),
        _ => panic!("expected 32 or native"),
    }
    println!("growths={growth} peak={peak} retained={retained}");
}
