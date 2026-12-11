//! BLAKE3 — single-stream and rayon-parallel (`update_rayon`).

use crate::registry::{Algorithm, Category, OutputBits};

/// Multi-threaded single stream. The pool's thread count is the concurrency
/// level, so one stream scales across exactly that many cores — the
/// counterpart to running that many independent single-stream hashes.
fn blake3_rayon(data: &[u8], pool: &rayon::ThreadPool) {
    let mut hasher = blake3::Hasher::new();
    pool.install(|| hasher.update_rayon(data));
    std::hint::black_box(hasher.finalize());
}

pub fn algorithms() -> Vec<Algorithm> {
    const C: Category = Category::Cryptographic;
    let single = hash!(bytes | d | *blake3::hash(d).as_bytes());
    vec![
        Algorithm::new("BLAKE3", "blake3", OutputBits::Fixed(256), C, single)
            .notes("Single-stream; runtime SIMD dispatch (SSE2/SSE4.1/AVX2/AVX-512/NEON)"),
        Algorithm::new(
            "BLAKE3 (rayon)",
            "blake3",
            OutputBits::Fixed(256),
            C,
            single,
        )
        .parallel(blake3_rayon)
        .notes("Multi-threaded single stream via update_rayon"),
    ]
}
