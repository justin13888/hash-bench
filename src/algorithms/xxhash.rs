//! xxHash family.

use crate::registry::{Algorithm, Category, OutputBits};
use xxhash_rust::{xxh3, xxh32, xxh64};

pub fn algorithms() -> Vec<Algorithm> {
    const NC: Category = Category::NonCryptographic;
    vec![
        Algorithm::new(
            "XXH32",
            "xxhash-rust",
            OutputBits::Fixed(32),
            NC,
            hash!(int | d | xxh32::xxh32(d, 0)),
        ),
        Algorithm::new(
            "XXH64",
            "xxhash-rust",
            OutputBits::Fixed(64),
            NC,
            hash!(int | d | xxh64::xxh64(d, 0)),
        ),
        Algorithm::new(
            "XXH3_64",
            "xxhash-rust",
            OutputBits::Fixed(64),
            NC,
            hash!(int | d | xxh3::xxh3_64(d)),
        )
        .keyed(false)
        .notes("Used by Linux kernel, rsync"),
        Algorithm::new(
            "XXH3_128",
            "xxhash-rust",
            OutputBits::Fixed(128),
            NC,
            hash!(int | d | xxh3::xxh3_128(d)),
        )
        .keyed(false),
    ]
}
