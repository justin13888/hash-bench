//! HighwayHash.

use crate::registry::{Algorithm, Category, OutputBits};
use highway::{HighwayHash, HighwayHasher};

fn h256(d: &[u8]) -> [u8; 32] {
    let w = HighwayHasher::default().hash256(d);
    let mut out = [0u8; 32];
    for (i, x) in w.iter().enumerate() {
        out[i * 8..i * 8 + 8].copy_from_slice(&x.to_be_bytes());
    }
    out
}

pub fn algorithms() -> Vec<Algorithm> {
    const NC: Category = Category::NonCryptographic;
    vec![
        Algorithm::new(
            "HighwayHash-64",
            "highway",
            OutputBits::Fixed(64),
            NC,
            hash!(int | d | HighwayHasher::default().hash64(d)),
        )
        .keyed(true)
        .notes("Google; SipHash alternative"),
        Algorithm::new(
            "HighwayHash-128",
            "highway",
            OutputBits::Fixed(128),
            NC,
            hash!(
                int | d | {
                    let [a, b] = HighwayHasher::default().hash128(d);
                    (u128::from(a) << 64) | u128::from(b)
                }
            ),
        )
        .keyed(true),
        Algorithm::new(
            "HighwayHash-256",
            "highway",
            OutputBits::Fixed(256),
            NC,
            hash!(bytes | d | h256(d)),
        )
        .keyed(true),
    ]
}
