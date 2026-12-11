//! wyhash — the current upstream "final4" revision via `wyhash-final4`
//! (fastest in our bake-off). Earlier versions of this benchmark measured the
//! obsolete v1 algorithm from the `wyhash` crate.

use crate::registry::{Algorithm, Category, CrateFlag, OutputBits};
use wyhash_final4::WyHash64;
use wyhash_final4::generics::WyHashVariant;

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "wyhash",
            "wyhash-final4",
            OutputBits::Fixed(64),
            Category::NonCryptographic,
            hash!(int | d | WyHash64::with_seed(0).hash(d)),
        )
        .flags(&[CrateFlag::Stale, CrateFlag::LowAdoption])
        .notes("final4 revision; basis of Go's runtime hash and Zig's std hash"),
    ]
}
