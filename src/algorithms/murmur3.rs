//! MurmurHash3 x64_128 via `fastmurmur3` (bit-identical to `murmur3`, ~2×
//! faster in our bake-off).

use crate::registry::{Algorithm, Category, CrateFlag, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "MurmurHash3",
            "fastmurmur3",
            OutputBits::Fixed(128),
            Category::NonCryptographic,
            hash!(int | d | fastmurmur3::hash(d)),
        )
        .flags(&[CrateFlag::Stale, CrateFlag::LowAdoption])
        .notes("x64 128-bit variant; used by Cassandra, Elasticsearch"),
    ]
}
