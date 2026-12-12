//! Streebog (GOST R 34.11-2012).

use super::rc;
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    const C: Category = Category::Cryptographic;
    const N: &str = "Russian standard (GOST R 34.11-2012)";
    vec![
        Algorithm::new(
            "Streebog-256",
            "streebog",
            OutputBits::Fixed(256),
            C,
            hash!(bytes | d | rc::<streebog::Streebog256>(d)),
        )
        .notes(N),
        Algorithm::new(
            "Streebog-512",
            "streebog",
            OutputBits::Fixed(512),
            C,
            hash!(bytes | d | rc::<streebog::Streebog512>(d)),
        )
        .notes(N),
    ]
}
