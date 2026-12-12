//! SHA-2 (NIST FIPS 180-4).
//!
//! SHA-256 uses `ring` (15–25% faster than `sha2` at ≥1 KiB in our bake-off;
//! both dispatch to x86 SHA-NI / ARMv8 SHA2). The rest use `sha2`: `ring` has
//! no SHA-224, and for the SHA-512 family the two were within noise. `sha2`
//! auto-detects SHA-NI / ARMv8 SHA2 (SHA-224) and ARMv8.2 SHA512.

use super::cpu::{ARMV8_SHA2, ARMV8_SHA512, SHA_NI};
use super::rc;
use crate::registry::{Algorithm, Category, HwFeature, OutputBits};

const SHA256_HW: &[HwFeature] = &[SHA_NI, ARMV8_SHA2];
const SHA512_HW: &[HwFeature] = &[ARMV8_SHA512];

pub fn algorithms() -> Vec<Algorithm> {
    const C: Category = Category::Cryptographic;
    vec![
        Algorithm::new(
            "SHA-224",
            "sha2",
            OutputBits::Fixed(224),
            C,
            hash!(bytes | d | rc::<sha2::Sha224>(d)),
        )
        .hw(SHA256_HW)
        .notes("NIST FIPS 180-4"),
        Algorithm::new(
            "SHA-256",
            "ring",
            OutputBits::Fixed(256),
            C,
            hash!(bytes | d | ring::digest::digest(&ring::digest::SHA256, d)),
        )
        .hw(SHA256_HW)
        .notes("NIST FIPS 180-4; used by Bitcoin, TLS"),
        Algorithm::new(
            "SHA-384",
            "sha2",
            OutputBits::Fixed(384),
            C,
            hash!(bytes | d | rc::<sha2::Sha384>(d)),
        )
        .hw(SHA512_HW)
        .notes("NIST FIPS 180-4; used by TLS"),
        Algorithm::new(
            "SHA-512",
            "sha2",
            OutputBits::Fixed(512),
            C,
            hash!(bytes | d | rc::<sha2::Sha512>(d)),
        )
        .hw(SHA512_HW)
        .notes("NIST FIPS 180-4"),
        Algorithm::new(
            "SHA-512/224",
            "sha2",
            OutputBits::Fixed(224),
            C,
            hash!(bytes | d | rc::<sha2::Sha512_224>(d)),
        )
        .hw(SHA512_HW)
        .notes("NIST FIPS 180-4"),
        Algorithm::new(
            "SHA-512/256",
            "sha2",
            OutputBits::Fixed(256),
            C,
            hash!(bytes | d | rc::<sha2::Sha512_256>(d)),
        )
        .hw(SHA512_HW)
        .notes("NIST FIPS 180-4"),
    ]
}
