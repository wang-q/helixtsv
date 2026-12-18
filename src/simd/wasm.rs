use super::DelimiterSearcher;
use core::arch::wasm32::*;

pub struct WasmSearcher(u8, u8);
impl DelimiterSearcher for WasmSearcher {
    unsafe fn new(tab: u8, newline: u8) -> Self {
        Self(tab, newline)
    }
    fn search<'a>(&'a self, bytes: &'a [u8]) -> impl Iterator<Item = usize> {
        let (a, b) = (u8x16_splat(self.0), u8x16_splat(self.1));
        let mut pos = 0;
        let mut mask = 0u16;
        std::iter::from_fn(move || loop {
            if mask != 0 {
                let lane = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                return Some(pos - 16 + lane);
            }
            if bytes.len() - pos < 16 {
                while pos < bytes.len() {
                    let c = bytes[pos];
                    pos += 1;
                    if c == self.0 || c == self.1 {
                        return Some(pos - 1);
                    }
                }
                return None;
            }
            // SAFETY: At least 16 bytes remain and v128_load accepts unaligned addresses.
            let block = unsafe { v128_load(bytes.as_ptr().add(pos).cast()) };
            mask = u8x16_bitmask(v128_or(u8x16_eq(block, a), u8x16_eq(block, b)));
            pos += 16;
        })
    }
}
