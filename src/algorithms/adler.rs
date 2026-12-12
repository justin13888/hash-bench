//! Adler-32 via `simd-adler32` (SIMD; ~6× faster than `adler2` in our bake-off).

use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "Adler32",
            "simd-adler32",
            OutputBits::Fixed(32),
            Category::NonCryptographic,
            hash!(int | d | simd_adler32::adler32(&d)),
        )
        .notes("Checksum used by zlib — included for reference"),
    ]
}
