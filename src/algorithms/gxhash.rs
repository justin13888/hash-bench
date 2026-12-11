//! gxhash — AES-round based; the crate refuses to compile without AES plus
//! SSE2 (x86) or NEON (aarch64) target features, so on other targets the
//! entry stays in the catalogue without a runner and is reported as skipped.
//! Metadata is identical either way so the catalogue is target-independent.

use super::cpu::{AES_NI_STATIC, ARMV8_AES_STATIC};
use crate::registry::{Algorithm, Category, OutputBits};

const REQUIRES: &str = "target features `aes` + `sse2` (x86) or `aes` + `neon` (aarch64)";

pub fn algorithms() -> Vec<Algorithm> {
    #[cfg(all(
        target_feature = "aes",
        any(target_feature = "sse2", target_feature = "neon")
    ))]
    let base = Algorithm::new(
        "gxhash",
        "gxhash",
        OutputBits::Fixed(64),
        Category::NonCryptographic,
        hash!(int | d | gxhash::gxhash64(d, 0)),
    )
    .requires(REQUIRES);
    #[cfg(not(all(
        target_feature = "aes",
        any(target_feature = "sse2", target_feature = "neon")
    )))]
    let base = Algorithm::unavailable(
        "gxhash",
        "gxhash",
        OutputBits::Fixed(64),
        Category::NonCryptographic,
        REQUIRES,
    );
    vec![
        base.keyed(false)
            .hw(&[AES_NI_STATIC, ARMV8_AES_STATIC])
            .notes("AES-round based; compile-time hardware requirement"),
    ]
}
