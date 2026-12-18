use super::DelimiterSearcher;
use std::arch::x86_64::*;

pub(crate) struct Avx2(u8, u8);
impl DelimiterSearcher for Avx2 {
    #[inline(always)]
    unsafe fn new(a: u8, b: u8) -> Self {
        Self(a, b)
    }
    #[inline(always)]
    fn search<'a>(&'a self, data: &'a [u8]) -> impl Iterator<Item = usize> {
        Hits {
            data,
            searcher: self,
            pos: 0,
            mask: 0,
        }
    }
}
struct Hits<'a> {
    data: &'a [u8],
    searcher: &'a Avx2,
    pos: usize,
    mask: u32,
}
impl Iterator for Hits<'_> {
    type Item = usize;
    #[inline(always)]
    fn next(&mut self) -> Option<usize> {
        let data = self.data;
        loop {
            if self.mask != 0 {
                let lane = self.mask.trailing_zeros() as usize;
                self.mask &= self.mask - 1;
                return Some(self.pos - 32 + lane);
            }
            if data.len() - self.pos < 32 {
                while self.pos < data.len() {
                    let c = data[self.pos];
                    self.pos += 1;
                    if c == self.searcher.0 || c == self.searcher.1 {
                        return Some(self.pos - 1);
                    }
                }
                return None;
            }
            // SAFETY: Construction requires AVX2. At least 32 bytes remain,
            // and loadu accepts arbitrary byte alignment.
            unsafe {
                let v = _mm256_loadu_si256(data.as_ptr().add(self.pos).cast());
                let a = _mm256_cmpeq_epi8(v, _mm256_set1_epi8(self.searcher.0 as i8));
                let b = _mm256_cmpeq_epi8(v, _mm256_set1_epi8(self.searcher.1 as i8));
                self.mask = _mm256_movemask_epi8(_mm256_or_si256(a, b)) as u32;
            }
            self.pos += 32;
        }
    }
}
