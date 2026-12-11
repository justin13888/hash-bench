//! rapidhash — the official successor to wyhash.

use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "rapidhash",
            "rapidhash",
            OutputBits::Fixed(64),
            Category::NonCryptographic,
            hash!(int | d | rapidhash::v3::rapidhash_v3(d)),
        )
        .keyed(false)
        .notes("v3; official wyhash successor, portable"),
    ]
}
