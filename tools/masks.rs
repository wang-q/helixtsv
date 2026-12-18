use std::{hint::black_box, time::Instant};
#[cfg(target_arch = "x86_64")]
fn bits(block: &[u8; 16], split: bool) -> u16 {
    use std::arch::x86_64::*;
    // SAFETY: x86_64 includes SSE2 and the array has 16 bytes, unaligned loads are valid.
    unsafe {
        let v = _mm_loadu_si128(block.as_ptr().cast());
        let a = _mm_cmpeq_epi8(v, _mm_set1_epi8(9));
        let b = _mm_cmpeq_epi8(v, _mm_set1_epi8(10));
        (if split {
            _mm_movemask_epi8(a) | _mm_movemask_epi8(b)
        } else {
            _mm_movemask_epi8(_mm_or_si128(a, b))
        }) as u16
    }
}
#[cfg(target_arch = "wasm32")]
fn bits(block: &[u8; 16], split: bool) -> u16 {
    use std::arch::wasm32::*;
    // SAFETY: The build enables SIMD128 and the input is exactly one unaligned vector.
    let v = unsafe { v128_load(block.as_ptr().cast()) };
    let a = u8x16_eq(v, u8x16_splat(9));
    let b = u8x16_eq(v, u8x16_splat(10));
    if split {
        u8x16_bitmask(a) | u8x16_bitmask(b)
    } else {
        u8x16_bitmask(v128_or(a, b))
    }
}
const fn table() -> [[usize; 8]; 256] {
    let mut t = [[0; 8]; 256];
    let mut i = 1;
    while i < 256 {
        let mut m = i;
        let mut j = 0;
        while m != 0 {
            t[i][j] = m.trailing_zeros() as usize;
            j += 1;
            m &= m - 1;
        }
        i += 1;
    }
    t
}
static LUT: [[usize; 8]; 256] = table();
fn scan<const N: usize, const SPLIT: bool, const LOOKUP: bool>(data: &[u8], out: &mut Vec<usize>) {
    out.clear();
    let mut chunks = data.chunks_exact(16 * N);
    for (i, chunk) in chunks.by_ref().enumerate() {
        let mut mask = 0u64;
        for j in 0..N {
            mask |= (bits(chunk[j * 16..][..16].try_into().unwrap(), SPLIT) as u64) << (j * 16);
        }
        let mut base = i * 16 * N;
        while mask != 0 {
            if LOOKUP {
                let byte = mask as u8;
                for &lane in &LUT[byte as usize][..byte.count_ones() as usize] {
                    out.push(base + lane);
                }
                mask >>= 8;
                base += 8;
            } else {
                out.push(base + mask.trailing_zeros() as usize);
                mask &= mask - 1;
            }
        }
    }
    let rest = chunks.remainder();
    for (i, b) in rest.iter().enumerate() {
        if matches!(b, 9 | 10) {
            out.push(data.len() - rest.len() + i);
        }
    }
}
fn main() {
    for (name, f) in [
        (
            "single",
            scan::<1, false, false> as fn(&[u8], &mut Vec<usize>),
        ),
        ("split", scan::<1, true, false>),
        ("four", scan::<4, false, false>),
        ("lookup", scan::<4, false, true>),
    ] {
        let mut out = vec![];
        for stride in [1, 5, 65] {
            let data: Vec<_> = (0..1048579)
                .map(|i| {
                    if i % 101 == 0 {
                        10
                    } else if i % stride == 0 {
                        9
                    } else {
                        120
                    }
                })
                .collect();
            for len in (0..130).chain([data.len() - 1]) {
                let input = &data[1..1 + len];
                f(input, &mut out);
                assert!(out.iter().copied().eq(input
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| matches!(**b, 9 | 10))
                    .map(|(i, _)| i)));
            }
            let mut times = vec![];
            for i in 0..20 {
                let t = Instant::now();
                f(black_box(&data), &mut out);
                black_box(&out);
                if i >= 5 {
                    times.push(t.elapsed().as_nanos());
                }
            }
            times.sort();
            println!("{name} {stride} {}", times[7]);
        }
    }
}
