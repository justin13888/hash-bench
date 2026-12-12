//! SHA-3 / SHAKE (NIST FIPS 202) and pre-NIST Keccak. SHAKE lives in the
//! `shake` crate since `sha3` 0.12. The `keccak` backend
//! auto-detects the ARMv8.2 SHA3 instructions.

use super::cpu::ARMV8_SHA3;
use super::{rc, rc_xof};
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    const C: Category = Category::Cryptographic;
    let hw = &[ARMV8_SHA3];
    vec![
        Algorithm::new(
            "SHA3-224",
            "sha3",
            OutputBits::Fixed(224),
            C,
            hash!(bytes | d | rc::<sha3::Sha3_224>(d)),
        )
        .hw(hw)
        .notes("NIST FIPS 202"),
        Algorithm::new(
            "SHA3-256",
            "sha3",
            OutputBits::Fixed(256),
            C,
            hash!(bytes | d | rc::<sha3::Sha3_256>(d)),
        )
        .hw(hw)
        .notes("NIST FIPS 202"),
        Algorithm::new(
            "SHA3-384",
            "sha3",
            OutputBits::Fixed(384),
            C,
            hash!(bytes | d | rc::<sha3::Sha3_384>(d)),
        )
        .hw(hw)
        .notes("NIST FIPS 202"),
        Algorithm::new(
            "SHA3-512",
            "sha3",
            OutputBits::Fixed(512),
            C,
            hash!(bytes | d | rc::<sha3::Sha3_512>(d)),
        )
        .hw(hw)
        .notes("NIST FIPS 202"),
        Algorithm::new(
            "SHAKE128",
            "shake",
            OutputBits::Xof { benched_bits: 256 },
            C,
            hash!(bytes | d | rc_xof::<shake::Shake128, 32>(d)),
        )
        .hw(hw)
        .notes("NIST FIPS 202; benchmarked at 256-bit output"),
        Algorithm::new(
            "SHAKE256",
            "shake",
            OutputBits::Xof { benched_bits: 512 },
            C,
            hash!(bytes | d | rc_xof::<shake::Shake256, 64>(d)),
        )
        .hw(hw)
        .notes("NIST FIPS 202; benchmarked at 512-bit output"),
        Algorithm::new(
            "Keccak-224",
            "sha3",
            OutputBits::Fixed(224),
            C,
            hash!(bytes | d | rc::<sha3::Keccak224>(d)),
        )
        .hw(hw)
        .notes("Pre-NIST Keccak"),
        Algorithm::new(
            "Keccak-256",
            "sha3",
            OutputBits::Fixed(256),
            C,
            hash!(bytes | d | rc::<sha3::Keccak256>(d)),
        )
        .hw(hw)
        .notes("Pre-NIST Keccak; used by Ethereum"),
        Algorithm::new(
            "Keccak-384",
            "sha3",
            OutputBits::Fixed(384),
            C,
            hash!(bytes | d | rc::<sha3::Keccak384>(d)),
        )
        .hw(hw)
        .notes("Pre-NIST Keccak"),
        Algorithm::new(
            "Keccak-512",
            "sha3",
            OutputBits::Fixed(512),
            C,
            hash!(bytes | d | rc::<sha3::Keccak512>(d)),
        )
        .hw(hw)
        .notes("Pre-NIST Keccak"),
    ]
}
