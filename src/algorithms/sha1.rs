//! SHA-1 — `sha1` auto-detects x86 SHA-NI / ARMv8 SHA1 at runtime.

use super::cpu::{ARMV8_SHA1, SHA_NI};
use super::rc;
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "SHA-1",
            "sha1",
            OutputBits::Fixed(160),
            Category::Cryptographic,
            hash!(bytes | d | rc::<sha1::Sha1>(d)),
        )
        .hw(&[SHA_NI, ARMV8_SHA1])
        .notes("Broken — included for reference only"),
    ]
}
