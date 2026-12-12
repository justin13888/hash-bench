//! BLAKE2 (RFC 7693).

use super::rc;
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    const C: Category = Category::Cryptographic;
    vec![
        Algorithm::new(
            "BLAKE2b512",
            "blake2",
            OutputBits::Fixed(512),
            C,
            hash!(bytes | d | rc::<blake2::Blake2b512>(d)),
        )
        .notes("RFC 7693; used by WireGuard, Argon2"),
        Algorithm::new(
            "BLAKE2b256",
            "blake2",
            OutputBits::Fixed(256),
            C,
            hash!(bytes | d | rc::<blake2::Blake2b256>(d)),
        )
        .notes("RFC 7693"),
        Algorithm::new(
            "BLAKE2s256",
            "blake2",
            OutputBits::Fixed(256),
            C,
            hash!(bytes | d | rc::<blake2::Blake2s256>(d)),
        )
        .notes("RFC 7693; used by WireGuard"),
    ]
}
