//! KangarooTwelve (RFC 9861) — a reduced-round, tree-hashed Keccak XOF.

use super::cpu::ARMV8_SHA3;
use super::rc_xof;
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "KangarooTwelve",
            "k12",
            OutputBits::Xof { benched_bits: 256 },
            Category::Cryptographic,
            hash!(bytes | d | rc_xof::<k12::Kt128, 32>(d)),
        )
        .hw(&[ARMV8_SHA3])
        .notes("RFC 9861 KT128; benchmarked at 256-bit output"),
    ]
}
