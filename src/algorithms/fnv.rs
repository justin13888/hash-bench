//! FNV-1a (64-bit).

use super::std_hasher;
use crate::registry::{Algorithm, Category, CrateFlag, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "FNV-1a",
            "fnv",
            OutputBits::Fixed(64),
            Category::NonCryptographic,
            hash!(int | d | std_hasher(fnv::FnvHasher::default(), d)),
        )
        .flags(&[CrateFlag::Stale])
        .notes("Go `hash/fnv` standard library; crate is feature-complete"),
    ]
}
