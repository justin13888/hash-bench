//! Algorithm catalogue export — the single source of truth for the web
//! dashboard's category/metadata tables. See `schema/algorithms.v4.schema.json`.
//!
//! The catalogue is target-independent: it lists every algorithm regardless
//! of the host, with the HW features each implementation *may* use. Which
//! were actually used is per-device and lives in each results report.

use serde::Serialize;

/// Version of the algorithms JSON format. Bump on breaking changes.
///
/// v4: one implementation per algorithm (no `variant`); `may_use_hw_features`,
/// `requires`, and `crate_flags` replace the v3 hardware tags.
pub const SCHEMA_VERSION: u32 = 4;

/// The full algorithm catalogue for the enabled feature set.
#[derive(Serialize)]
pub struct MetadataReport {
    pub schema_version: u32,
    pub algorithms: Vec<AlgorithmMeta>,
}

/// Serializable metadata for one algorithm.
#[derive(Serialize)]
pub struct AlgorithmMeta {
    pub name: String,
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// Digest width in bits (the benchmarked width for XOFs).
    pub output_bits: u16,
    /// `"fixed"` or `"xof"`.
    pub output_kind: String,
    /// `"cryptographic"` or `"non-cryptographic"`.
    pub category: String,
    /// Whether the algorithm parallelises a single stream internally.
    pub internally_parallel: bool,
    /// Whether the benchmarked entry consumes a key/seed.
    pub keyed: bool,
    /// Whether the entry is a keyed hash with documented HashDoS hardening.
    pub dos_resistant: bool,
    /// Dedicated ISA features the implementation may dispatch to.
    pub may_use_hw_features: Vec<String>,
    /// Compile-time requirement, if the crate cannot build on every target.
    pub requires: Option<String>,
    /// Crate health flags: `"stale"`, `"low-adoption"`.
    pub crate_flags: Vec<String>,
    pub notes: String,
}

/// Build the algorithm catalogue from the active [`crate::registry`].
pub fn metadata_report() -> MetadataReport {
    let algorithms = crate::registry()
        .into_iter()
        .map(|a| AlgorithmMeta {
            name: a.name.to_string(),
            crate_name: a.crate_name.to_string(),
            output_bits: a.output.bits(),
            output_kind: a.output.kind().to_string(),
            category: a.category.as_str().to_string(),
            internally_parallel: a.internally_parallel(),
            keyed: a.keyed,
            dos_resistant: a.dos_resistant,
            may_use_hw_features: a.hw_features.iter().map(|f| f.label.to_string()).collect(),
            requires: a.requires.map(str::to_string),
            crate_flags: a
                .crate_flags
                .iter()
                .map(|f| f.as_str().to_string())
                .collect(),
            notes: a.notes.to_string(),
        })
        .collect();

    MetadataReport {
        schema_version: SCHEMA_VERSION,
        algorithms,
    }
}
