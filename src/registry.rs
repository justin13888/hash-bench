//! Algorithm metadata types.
//!
//! Every hash family lives in its own module under [`crate::algorithms`] and
//! exposes an `algorithms() -> Vec<Algorithm>` function. [`crate::registry`]
//! aggregates them, conditionally on the enabled Cargo features, into the
//! catalogue that the benchmark engine, `verify`, and the `metadata` CLI
//! subcommand consume.
//!
//! Each algorithm has exactly **one** implementation: the fastest well-founded
//! Rust crate we found (see README "Implementation choices"). Whether that
//! implementation used dedicated hardware instructions on a given device is a
//! *per-run* fact, recorded in the report from [`Algorithm::hw_features_used`].
//!
//! The catalogue is target-independent: the same entries are listed on every
//! target, so results from any device can be verified on any host. An entry
//! whose crate cannot be compiled for the current target (see
//! [`Algorithm::requires`]) has no runner and is reported as skipped.

/// Cryptographic classification of a hash algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// Designed to resist collision/preimage attacks.
    Cryptographic,
    /// Built for speed (checksums, hash-table hashers); not collision-resistant.
    NonCryptographic,
}

impl Category {
    /// Stable lowercase token used by the web app and the metadata JSON.
    pub const fn as_str(self) -> &'static str {
        match self {
            Category::Cryptographic => "cryptographic",
            Category::NonCryptographic => "non-cryptographic",
        }
    }
}

/// Output size of a hash algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputBits {
    /// Fixed-width digest, e.g. `Fixed(256)` for SHA-256.
    Fixed(u16),
    /// Extendable-output function. Records the bit length used in the benchmark.
    Xof { benched_bits: u16 },
}

impl OutputBits {
    /// Stable token: `"fixed"` or `"xof"`.
    pub const fn kind(self) -> &'static str {
        match self {
            OutputBits::Fixed(_) => "fixed",
            OutputBits::Xof { .. } => "xof",
        }
    }

    /// The digest width in bits (the benchmarked width for XOFs).
    pub const fn bits(self) -> u16 {
        match self {
            OutputBits::Fixed(b) => b,
            OutputBits::Xof { benched_bits } => benched_bits,
        }
    }
}

/// How an algorithm consumes threads while hashing a single buffer.
#[derive(Clone, Copy)]
pub enum Runner {
    /// Hashes one buffer on the calling thread. The benchmark runs `concurrency`
    /// of these in parallel to measure aggregate throughput.
    SingleStream(fn(&[u8])),
    /// Internally parallel: hashes one buffer using the supplied rayon pool.
    /// The pool's thread count is the concurrency level, so a single-stream
    /// run scales across cores (e.g. BLAKE3's `update_rayon`).
    ParallelStream(fn(&[u8], &rayon::ThreadPool)),
}

/// A dedicated ISA extension an implementation may dispatch to (SHA, AES,
/// carry-less multiply, CRC32 instructions). Generic SIMD (SSE/AVX/NEON) is
/// deliberately *not* tracked: nearly every fast hash vectorises, so it says
/// nothing about "hardware acceleration" in the sense users care about.
#[derive(Clone, Copy)]
pub struct HwFeature {
    /// Stable label, e.g. `"sha-ni"`, `"armv8-sha2"`, `"pmull"`.
    pub label: &'static str,
    /// Whether the implementation will actually use this feature on the
    /// current host — a runtime CPUID/HWCAP check for runtime-dispatching
    /// crates, or `cfg!(target_feature)` for compile-time-selecting ones.
    pub detect: fn() -> bool,
}

/// Surface-level health signals for the *Rust crate* (not the algorithm).
/// See README "Implementation choices" for the thresholds and snapshot date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrateFlag {
    /// No release in the 24 months before the snapshot date.
    Stale,
    /// Under ~500k downloads in the last 90 days *and* under 100 GitHub stars.
    LowAdoption,
}

impl CrateFlag {
    pub const fn as_str(self) -> &'static str {
        match self {
            CrateFlag::Stale => "stale",
            CrateFlag::LowAdoption => "low-adoption",
        }
    }
}

/// `(runner, digest)` pair produced by the `hash!` macro.
pub type HashFns = (fn(&[u8]), fn(&[u8]) -> Vec<u8>);

/// One benchmarkable hash algorithm together with all of its metadata.
#[derive(Clone, Copy)]
pub struct Algorithm {
    /// Canonical algorithm name, e.g. `"SHA-256"`. Unique across the registry
    /// and used as the result key.
    pub name: &'static str,
    /// Backing crate as published on crates.io, e.g. `"sha2"`. Its locked
    /// version is recorded in every report.
    pub crate_name: &'static str,
    /// Digest output size.
    pub output: OutputBits,
    /// Cryptographic vs non-cryptographic.
    pub category: Category,
    /// Human-readable notes (standards, provenance, production usage).
    pub notes: &'static str,
    /// How the algorithm is invoked and threaded. `None` when the crate could
    /// not be compiled for this target (see [`Self::requires`]).
    pub runner: Option<Runner>,
    /// Returns the digest of the input using the same code path as the
    /// runner. Used only by known-answer tests, never timed.
    pub digest: fn(&[u8]) -> Vec<u8>,
    /// Compile-time requirement for algorithms that cannot build everywhere,
    /// e.g. gxhash needs AES + SSE2/NEON. Only such algorithms may appear in
    /// a report's `skipped` list.
    pub requires: Option<&'static str>,
    /// Whether the benchmarked entry consumes a key. Describes what was
    /// measured, not what the algorithm can theoretically support.
    pub keyed: bool,
    /// Whether the benchmarked entry is a keyed hash designed with documented
    /// HashDoS / adversarial-input hardening. Implies [`Self::keyed`].
    pub dos_resistant: bool,
    /// Dedicated ISA extensions this implementation may use (all
    /// architectures; detection returns `false` off-architecture).
    pub hw_features: &'static [HwFeature],
    /// Crate health flags (stale, low adoption).
    pub crate_flags: &'static [CrateFlag],
}

impl Algorithm {
    /// A single-stream, unkeyed entry with no HW features or flags. Refine
    /// with the builder methods below.
    pub const fn new(
        name: &'static str,
        crate_name: &'static str,
        output: OutputBits,
        category: Category,
        (run, digest): HashFns,
    ) -> Self {
        Self {
            name,
            crate_name,
            output,
            category,
            notes: "",
            runner: Some(Runner::SingleStream(run)),
            digest,
            requires: None,
            keyed: false,
            dos_resistant: false,
            hw_features: &[],
            crate_flags: &[],
        }
    }

    /// An entry whose crate cannot be compiled for this target. It stays in
    /// the catalogue (so verification is target-independent) but has no
    /// runner; reports list it as skipped with `requires` as the reason.
    pub const fn unavailable(
        name: &'static str,
        crate_name: &'static str,
        output: OutputBits,
        category: Category,
        requires: &'static str,
    ) -> Self {
        let mut a = Self::new(name, crate_name, output, category, (|_| {}, |_| Vec::new()));
        a.runner = None;
        a.requires = Some(requires);
        a
    }

    /// Declare a compile-time requirement for an entry that *did* compile.
    pub const fn requires(mut self, requirement: &'static str) -> Self {
        self.requires = Some(requirement);
        self
    }

    pub const fn notes(mut self, notes: &'static str) -> Self {
        self.notes = notes;
        self
    }

    pub const fn parallel(mut self, run: fn(&[u8], &rayon::ThreadPool)) -> Self {
        self.runner = Some(Runner::ParallelStream(run));
        self
    }

    pub const fn keyed(mut self, dos_resistant: bool) -> Self {
        self.keyed = true;
        self.dos_resistant = dos_resistant;
        self
    }

    pub const fn hw(mut self, features: &'static [HwFeature]) -> Self {
        self.hw_features = features;
        self
    }

    pub const fn flags(mut self, flags: &'static [CrateFlag]) -> Self {
        self.crate_flags = flags;
        self
    }

    /// Whether the algorithm parallelises a single stream internally.
    pub fn internally_parallel(&self) -> bool {
        matches!(self.runner, Some(Runner::ParallelStream(_)))
    }

    /// Labels of the HW features this implementation uses on this host.
    pub fn hw_features_used(&self) -> Vec<&'static str> {
        self.hw_features
            .iter()
            .filter(|f| (f.detect)())
            .map(|f| f.label)
            .collect()
    }
}
