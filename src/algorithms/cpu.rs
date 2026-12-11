//! Dedicated-instruction HW features that backing crates dispatch to, with a
//! runtime detector each. An algorithm lists the features its crate *may*
//! use (from reading the crate's dispatch code); the report records which of
//! them were present on the device — i.e. which the crate will have used.
//!
//! Detectors return `false` off-architecture so every list is
//! target-independent. Compile-time-selected implementations (AHash, gxhash)
//! use the `*_STATIC` variants, which test `cfg!(target_feature)` instead.

use crate::registry::HwFeature;

macro_rules! x86 {
    ($f:tt) => {{
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            std::arch::is_x86_feature_detected!($f)
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            false
        }
    }};
}

macro_rules! arm {
    ($f:tt) => {{
        #[cfg(target_arch = "aarch64")]
        {
            std::arch::is_aarch64_feature_detected!($f)
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            false
        }
    }};
}

// ── x86 ─────────────────────────────────────────────────────────────────────
pub const SHA_NI: HwFeature = HwFeature {
    label: "sha-ni",
    detect: || x86!("sha") && x86!("sse4.1"),
};
pub const PCLMULQDQ: HwFeature = HwFeature {
    label: "pclmulqdq",
    detect: || x86!("pclmulqdq"),
};
pub const VPCLMULQDQ: HwFeature = HwFeature {
    label: "vpclmulqdq",
    detect: || x86!("vpclmulqdq"),
};
pub const SSE42_CRC32: HwFeature = HwFeature {
    label: "sse4.2-crc32",
    detect: || x86!("sse4.2"),
};
/// AES-NI compiled in via `target_feature` (compile-time selection).
pub const AES_NI_STATIC: HwFeature = HwFeature {
    label: "aes-ni",
    detect: || {
        cfg!(all(
            any(target_arch = "x86", target_arch = "x86_64"),
            target_feature = "aes"
        ))
    },
};

// ── aarch64 ─────────────────────────────────────────────────────────────────
/// Rust exposes the ARMv8 SHA1 and SHA256 instructions under one `sha2` flag.
pub const ARMV8_SHA1: HwFeature = HwFeature {
    label: "armv8-sha1",
    detect: || arm!("sha2"),
};
pub const ARMV8_SHA2: HwFeature = HwFeature {
    label: "armv8-sha2",
    detect: || arm!("sha2"),
};
/// ARMv8.2 SHA512 instructions (exposed under Rust's `sha3` flag).
pub const ARMV8_SHA512: HwFeature = HwFeature {
    label: "armv8-sha512",
    detect: || arm!("sha3"),
};
/// ARMv8.2 SHA3 instructions (EOR3/RAX1/XAR/BCAX).
pub const ARMV8_SHA3: HwFeature = HwFeature {
    label: "armv8-sha3",
    detect: || arm!("sha3"),
};
/// PMULL carry-less multiply (exposed under Rust's `aes` flag).
pub const PMULL: HwFeature = HwFeature {
    label: "pmull",
    detect: || arm!("aes"),
};
pub const ARMV8_CRC: HwFeature = HwFeature {
    label: "armv8-crc",
    detect: || arm!("crc"),
};
/// ARMv8 AES compiled in via `target_feature` (compile-time selection).
pub const ARMV8_AES_STATIC: HwFeature = HwFeature {
    label: "armv8-aes",
    detect: || cfg!(all(target_arch = "aarch64", target_feature = "aes")),
};
