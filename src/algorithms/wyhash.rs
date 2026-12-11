//! wyhash — the "final3" revision (the `wyhash` crate also ships the
//! obsolete v1 algorithm, which earlier versions of this benchmark measured).

use crate::registry::{Algorithm, Category, OutputBits};
use std::sync::LazyLock;

/// Default secret for seed 0, derived once (deriving it is expensive).
static SECRET: LazyLock<[u64; 4]> = LazyLock::new(|| wyhash::final3::make_secret(0));

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "wyhash",
            "wyhash",
            OutputBits::Fixed(64),
            Category::NonCryptographic,
            hash!(int | d | wyhash::final3::wyhash(d, 0, *SECRET)),
        )
        .notes("final3 revision; basis of Go's runtime hash and Zig's std hash"),
    ]
}
