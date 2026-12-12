//! aHash. The AES-vs-fallback selection is **compile-time** (decided by the
//! crate's build script): the AES hasher is used only on x86/x86_64 built
//! with `target_feature = "aes"`. On aarch64 it additionally needs the
//! nightly-only `nightly-arm-aes` feature, so on stable Rust — every Apple
//! Silicon Mac and phone here — AHash runs its portable fallback. Digests
//! differ between the two paths.

use super::cpu::AES_NI_STATIC;
use super::std_hasher;
use crate::registry::{Algorithm, Category, OutputBits};
use std::hash::BuildHasher;

/// Fixed keys: `AHasher::default()` draws random keys per process when `std`
/// is enabled, which would make digests non-reproducible.
const STATE: ahash::RandomState = ahash::RandomState::with_seeds(1, 2, 3, 4);

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "AHash",
            "ahash",
            OutputBits::Fixed(64),
            Category::NonCryptographic,
            hash!(int | d | std_hasher(STATE.build_hasher(), d)),
        )
        .keyed(true)
        .hw(&[AES_NI_STATIC])
        .notes(
            "AES rounds on x86 built with target_feature=\"aes\"; portable fallback elsewhere \
             (incl. all aarch64 on stable Rust)",
        ),
    ]
}
