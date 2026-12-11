//! Hash algorithm families, one module per family.
//!
//! Each family module is gated behind its own Cargo feature and exposes
//! `algorithms() -> Vec<Algorithm>`. [`crate::registry`] aggregates whichever
//! families are enabled.
//!
//! Every entry is built with the [`hash!`] macro, which derives both the
//! benchmark runner and a digest function from one expression, so the
//! known-answer tests exercise exactly the code the benchmark times.

pub mod cpu;

/// Build `(runner, digest)` function pointers from a single hashing
/// expression over the input slice.
///
/// - `hash!(bytes |d| expr)` — `expr` yields something `AsRef<[u8]>`.
/// - `hash!(int |d| expr)` — `expr` yields an unsigned integer, rendered
///   big-endian (the conventional hex form for CRCs and non-crypto hashes).
#[allow(unused_macros)] // unused when built with no algorithm families
macro_rules! hash {
    (bytes |$d:ident| $e:expr) => {
        (
            (|$d: &[u8]| {
                std::hint::black_box($e);
            }) as fn(&[u8]),
            (|$d: &[u8]| -> Vec<u8> { AsRef::<[u8]>::as_ref(&$e).to_vec() })
                as fn(&[u8]) -> Vec<u8>,
        )
    };
    (int |$d:ident| $e:expr) => {
        (
            (|$d: &[u8]| {
                std::hint::black_box($e);
            }) as fn(&[u8]),
            (|$d: &[u8]| -> Vec<u8> { ($e).to_be_bytes().to_vec() }) as fn(&[u8]) -> Vec<u8>,
        )
    };
}

/// Hash with a `std::hash::Hasher` and return `finish()`.
#[allow(dead_code)]
pub(crate) fn std_hasher<H: std::hash::Hasher>(mut h: H, data: &[u8]) -> u64 {
    h.write(data);
    h.finish()
}

/// One-shot RustCrypto fixed-output digest.
#[cfg(any(
    feature = "blake2",
    feature = "sha1",
    feature = "sha2",
    feature = "sha3",
    feature = "md5",
    feature = "ripemd",
    feature = "sm3",
    feature = "streebog",
    feature = "kupyna",
    feature = "whirlpool",
    feature = "ascon"
))]
pub(crate) fn rc<D: digest::Digest>(data: &[u8]) -> digest::Output<D> {
    D::digest(data)
}

/// RustCrypto XOF, squeezed to `N` bytes.
#[cfg(any(feature = "sha3", feature = "k12"))]
pub(crate) fn rc_xof<D, const N: usize>(data: &[u8]) -> [u8; N]
where
    D: Default + digest::Update + digest::ExtendableOutput,
{
    use digest::XofReader;
    let mut h = D::default();
    h.update(data);
    let mut out = [0u8; N];
    h.finalize_xof().read(&mut out);
    out
}

#[cfg(feature = "adler")]
pub mod adler;
#[cfg(feature = "ahash")]
pub mod ahash;
#[cfg(feature = "ascon")]
pub mod ascon;
#[cfg(feature = "blake2")]
pub mod blake2;
#[cfg(feature = "blake3")]
pub mod blake3;
#[cfg(feature = "crc")]
pub mod crc;
#[cfg(feature = "farmhash")]
pub mod farmhash;
#[cfg(feature = "fnv")]
pub mod fnv;
#[cfg(feature = "foldhash")]
pub mod foldhash;
#[cfg(feature = "fxhash")]
pub mod fxhash;
#[cfg(feature = "gxhash")]
pub mod gxhash;
#[cfg(feature = "highway")]
pub mod highway;
#[cfg(feature = "k12")]
pub mod k12;
#[cfg(feature = "kupyna")]
pub mod kupyna;
#[cfg(feature = "md5")]
pub mod md5;
#[cfg(feature = "murmur3")]
pub mod murmur3;
#[cfg(feature = "rapidhash")]
pub mod rapidhash;
#[cfg(feature = "ripemd")]
pub mod ripemd;
#[cfg(feature = "sha1")]
pub mod sha1;
#[cfg(feature = "sha2")]
pub mod sha2;
#[cfg(feature = "sha3")]
pub mod sha3;
#[cfg(feature = "siphash")]
pub mod siphash;
#[cfg(feature = "sm3")]
pub mod sm3;
#[cfg(feature = "streebog")]
pub mod streebog;
#[cfg(feature = "whirlpool")]
pub mod whirlpool;
#[cfg(feature = "wyhash")]
pub mod wyhash;
#[cfg(feature = "xxhash")]
pub mod xxhash;
