//! Whirlpool (ISO/IEC 10118-3).

use super::rc;
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "Whirlpool",
            "whirlpool",
            OutputBits::Fixed(512),
            Category::Cryptographic,
            hash!(bytes | d | rc::<whirlpool::Whirlpool>(d)),
        )
        .notes("ISO/IEC 10118-3; used by VeraCrypt"),
    ]
}
