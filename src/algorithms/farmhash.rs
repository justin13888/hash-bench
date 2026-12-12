//! FarmHash (Fingerprint64 family via the pure-Rust `farmhash` port).

use crate::registry::{Algorithm, Category, CrateFlag, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "FarmHash",
            "farmhash",
            OutputBits::Fixed(64),
            Category::NonCryptographic,
            hash!(int | d | farmhash::hash64(d)),
        )
        .flags(&[CrateFlag::Stale])
        .notes("Google; used by TensorFlow"),
    ]
}
