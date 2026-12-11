//! FxHash — the hasher used internally by `rustc` (rustc-hash v2 algorithm).

use super::std_hasher;
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "FxHash",
            "rustc-hash",
            OutputBits::Fixed(64),
            Category::NonCryptographic,
            hash!(int | d | std_hasher(rustc_hash::FxHasher::default(), d)),
        )
        .notes("Used internally by `rustc` (rustc-hash v2 algorithm)"),
    ]
}
