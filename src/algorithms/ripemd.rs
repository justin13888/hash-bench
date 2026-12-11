//! RIPEMD family (ISO/IEC 10118-3).

use super::rc;
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    const C: Category = Category::Cryptographic;
    vec![
        Algorithm::new(
            "RIPEMD-128",
            "ripemd",
            OutputBits::Fixed(128),
            C,
            hash!(bytes | d | rc::<ripemd::Ripemd128>(d)),
        )
        .notes("ISO/IEC 10118-3"),
        Algorithm::new(
            "RIPEMD-160",
            "ripemd",
            OutputBits::Fixed(160),
            C,
            hash!(bytes | d | rc::<ripemd::Ripemd160>(d)),
        )
        .notes("ISO/IEC 10118-3; used by Bitcoin"),
        Algorithm::new(
            "RIPEMD-256",
            "ripemd",
            OutputBits::Fixed(256),
            C,
            hash!(bytes | d | rc::<ripemd::Ripemd256>(d)),
        )
        .notes("ISO/IEC 10118-3"),
        Algorithm::new(
            "RIPEMD-320",
            "ripemd",
            OutputBits::Fixed(320),
            C,
            hash!(bytes | d | rc::<ripemd::Ripemd320>(d)),
        )
        .notes("ISO/IEC 10118-3"),
    ]
}
