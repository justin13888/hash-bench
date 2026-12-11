//! Ascon-Hash256 (NIST SP 800-232).

use super::rc;
use crate::registry::{Algorithm, Category, CrateFlag, OutputBits};

pub fn algorithms() -> Vec<Algorithm> {
    vec![
        Algorithm::new(
            "Ascon-Hash256",
            "ascon-hash",
            OutputBits::Fixed(256),
            Category::Cryptographic,
            hash!(bytes | d | rc::<ascon_hash::AsconHash256>(d)),
        )
        .flags(&[CrateFlag::LowAdoption])
        .notes("NIST SP 800-232 lightweight standard"),
    ]
}
