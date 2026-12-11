//! foldhash — the default hasher of `hashbrown` since 0.15.

use super::std_hasher;
use crate::registry::{Algorithm, Category, OutputBits};
use std::hash::BuildHasher;

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "foldhash",
            "foldhash",
            OutputBits::Fixed(64),
            Category::NonCryptographic,
            hash!(int | d | std_hasher(foldhash::fast::FixedState::with_seed(0).build_hasher(), d)),
        )
        .keyed(false)
        .notes("`hashbrown` default since 0.15; `fast` variant, \"minimally DoS-resistant\""),
    ]
}
