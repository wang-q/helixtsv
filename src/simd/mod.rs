//! SIMD-accelerated TSV parsing implementations.
//!
//! This module provides architecture-specific SIMD implementations for
//! high-performance TSV delimiter searching.
//!
//! # Available Implementations
//!
//! - **SSE2** (`sse2`): x86_64 128-bit SIMD (all x86_64 CPUs)
//! - **AVX2** (opt-in with runtime detection on x86_64)
//! - **SIMD128** (wasm32 builds with simd128 enabled)
//! - **NEON** (`neon`): ARM aarch64 128-bit SIMD (all aarch64 CPUs)

#[cfg(target_arch = "x86_64")]
pub mod sse2;

#[cfg(target_arch = "aarch64")]
pub mod neon;

/// Trait for SIMD delimiter searchers.
///
/// This trait abstracts over the platform searchers, allowing
/// platform-agnostic code to use SIMD acceleration.
///
/// Note: CR (`\r`) is not searched directly. Instead, when a newline is found,
/// the caller should check if the preceding byte is CR and handle it accordingly.
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
pub trait DelimiterSearcher {
    /// Creates a new searcher for the given delimiter characters.
    ///
    /// # Safety
    ///
    /// The caller must ensure the CPU supports the selected instruction set
    /// for the entire search, including runtime AVX2 detection when required.
    unsafe fn new(tab: u8, newline: u8) -> Self
    where
        Self: Sized;

    /// Returns an iterator over all delimiter positions in the haystack.
    fn search<'a>(&'a self, haystack: &'a [u8]) -> impl Iterator<Item = usize>;
}

/// Whether this build has a SIMD backend. This does not report AVX2 selection.
#[inline]
pub fn is_simd_available() -> bool {
    #[cfg(any(
        all(target_arch = "wasm32", target_feature = "simd128"),
        target_arch = "x86_64",
        target_arch = "aarch64"
    ))]
    {
        true
    }
    #[cfg(not(any(
        all(target_arch = "wasm32", target_feature = "simd128"),
        target_arch = "x86_64",
        target_arch = "aarch64"
    )))]
    {
        false
    }
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod wasm;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub use wasm::WasmSearcher as SimdSearcher;

#[cfg(target_arch = "x86_64")]
pub(crate) mod avx2;
