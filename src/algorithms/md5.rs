//! MD5.

use super::rc;
use crate::registry::{Algorithm, Category, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "MD5",
            "md-5",
            OutputBits::Fixed(128),
            Category::Cryptographic,
            hash!(bytes | d | rc::<md5::Md5>(d)),
        )
        .notes("Broken — included for reference only"),
    ]
}
