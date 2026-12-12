//! Kupyna (DSTU 7564:2014).

use super::rc;
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    const C: Category = Category::Cryptographic;
    const N: &str = "Ukrainian national standard (DSTU 7564:2014)";
    vec![
        Algorithm::new(
            "Kupyna-224",
            "kupyna",
            OutputBits::Fixed(224),
            C,
            hash!(bytes | d | rc::<kupyna::Kupyna224>(d)),
        )
        .notes(N),
        Algorithm::new(
            "Kupyna-256",
            "kupyna",
            OutputBits::Fixed(256),
            C,
            hash!(bytes | d | rc::<kupyna::Kupyna256>(d)),
        )
        .notes(N),
        Algorithm::new(
            "Kupyna-384",
            "kupyna",
            OutputBits::Fixed(384),
            C,
            hash!(bytes | d | rc::<kupyna::Kupyna384>(d)),
        )
        .notes(N),
        Algorithm::new(
            "Kupyna-512",
            "kupyna",
            OutputBits::Fixed(512),
            C,
            hash!(bytes | d | rc::<kupyna::Kupyna512>(d)),
        )
        .notes(N),
    ]
}
