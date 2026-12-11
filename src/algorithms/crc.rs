//! CRC family — CRC32 (IEEE), CRC32C (Castagnoli) and CRC-64/XZ via
//! `crc-fast`, which dispatches at runtime to carry-less multiply
//! (PCLMULQDQ / VPCLMULQDQ / PMULL), CRC instructions, and EOR3.

use super::cpu::{ARMV8_CRC, ARMV8_SHA3, PCLMULQDQ, PMULL, SSE42_CRC32, VPCLMULQDQ};

use crate::registry::{Algorithm, Category, OutputBits};
use crc_fast::{CrcAlgorithm, checksum};

pub fn algorithms() -> Vec<Algorithm> {
    const NC: Category = Category::NonCryptographic;
    vec![
        Algorithm::new(
            "CRC32",
            "crc-fast",
            OutputBits::Fixed(32),
            NC,
            hash!(int | d | checksum(CrcAlgorithm::Crc32IsoHdlc, d) as u32),
        )
        .hw(&[PCLMULQDQ, VPCLMULQDQ, ARMV8_CRC, PMULL, ARMV8_SHA3])
        .notes("IEEE polynomial; used by zlib/gzip, PNG, Ethernet"),
        Algorithm::new(
            "CRC32C",
            "crc-fast",
            OutputBits::Fixed(32),
            NC,
            hash!(int | d | checksum(CrcAlgorithm::Crc32Iscsi, d) as u32),
        )
        .hw(&[
            SSE42_CRC32,
            PCLMULQDQ,
            VPCLMULQDQ,
            ARMV8_CRC,
            PMULL,
            ARMV8_SHA3,
        ])
        .notes("Castagnoli polynomial; used by iSCSI, Btrfs, LevelDB, gRPC"),
        Algorithm::new(
            "CRC64",
            "crc-fast",
            OutputBits::Fixed(64),
            NC,
            hash!(int | d | checksum(CrcAlgorithm::Crc64Xz, d)),
        )
        .hw(&[PCLMULQDQ, VPCLMULQDQ, PMULL, ARMV8_SHA3])
        .notes("CRC-64/XZ (ECMA-182 polynomial, reflected); used by xz"),
    ]
}
