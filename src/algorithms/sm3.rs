//! SM3 (GB/T 32905-2016).

use super::rc;
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "SM3",
            "sm3",
            OutputBits::Fixed(256),
            Category::Cryptographic,
            hash!(bytes | d | rc::<sm3::Sm3>(d)),
        )
        .notes("Chinese national standard (GB/T 32905-2016)"),
    ]
}
