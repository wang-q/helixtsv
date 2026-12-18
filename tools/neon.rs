fn weighted(x: [u8; 16]) -> u16 {
    let w = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
    #[cfg(target_arch = "aarch64")]
    // SAFETY: Both initialized arrays cover 16 lanes and AArch64 includes NEON.
    unsafe {
        use std::arch::aarch64::*;
        let y = vandq_u8(vld1q_u8(x.as_ptr()), vld1q_u8(w.as_ptr()));
        u16::from_le_bytes([vaddv_u8(vget_low_u8(y)), vaddv_u8(vget_high_u8(y))])
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut halves = [0; 2];
        for i in 0..16 {
            halves[i / 8] += x[i] & w[i];
        }
        u16::from_le_bytes(halves)
    }
}
fn scalar(x: [u8; 16]) -> u16 {
    x.iter()
        .enumerate()
        .fold(0, |m, (i, &v)| m | (((v != 0) as u16) << i))
}
fn main() {
    let inputs: Vec<_> = (0..=u16::MAX)
        .map(|m| std::array::from_fn(|i| if m & (1 << i) != 0 { 255 } else { 0 }))
        .collect();
    for f in [scalar as fn([u8; 16]) -> u16, weighted] {
        for (i, &x) in inputs.iter().enumerate() {
            assert_eq!(f(x), i as u16);
        }
        let t = std::time::Instant::now();
        for _ in 0..100 {
            for &x in &inputs {
                std::hint::black_box(f(std::hint::black_box(x)));
            }
        }
        println!("{} {:?}", std::env::consts::ARCH, t.elapsed());
    }
}
