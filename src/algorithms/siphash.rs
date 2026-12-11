//! SipHash family.

use super::std_hasher;
use crate::registry::{Algorithm, Category, OutputBits};
use siphasher::sip::{SipHasher13, SipHasher24};

pub fn algorithms() -> Vec<Algorithm> {
    const NC: Category = Category::NonCryptographic;
    vec![
        Algorithm::new(
            "SipHash-1-3",
            "siphasher",
            OutputBits::Fixed(64),
            NC,
            hash!(int | d | std_hasher(SipHasher13::new(), d)),
        )
        .keyed(true)
        .notes("Used by Python's `dict` default hasher"),
        Algorithm::new(
            "SipHash-2-4",
            "siphasher",
            OutputBits::Fixed(64),
            NC,
            hash!(int | d | std_hasher(SipHasher24::new(), d)),
        )
        .keyed(true)
        .notes("Rust `HashMap` default (via `DefaultHasher`)"),
    ]
}
