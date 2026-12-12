//! The standardized benchmark report — the cross-language contract with the
//! web dashboard and `verify`. See `schema/results.v4.schema.json`.

use serde::{Deserialize, Serialize};

use crate::provenance::BuildInfo;

/// Version of the results JSON format. Bump on breaking changes.
///
/// v4: one implementation per algorithm (no `variant`), plus `build`
/// provenance, `methodology_version`, per-algorithm crate versions and
/// HW features used, and start/finish timestamps.
pub const SCHEMA_VERSION: u32 = 4;

/// A complete per-device benchmark report.
#[derive(Serialize, Deserialize)]
pub struct Report {
    pub schema_version: u32,
    /// See [`crate::bench::METHODOLOGY_VERSION`].
    pub methodology_version: u32,
    pub started_at_unix_ms: u64,
    pub finished_at_unix_ms: u64,
    pub build: BuildInfo,
    pub platform: PlatformInfo,
    pub config: ReportConfig,
    /// One entry per algorithm that ran.
    pub algorithms: Vec<AlgorithmRun>,
    pub results: Vec<ResultRow>,
    /// Catalogue entries that could not run on this target (compile-time
    /// requirement unmet). Empty when nothing was skipped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<Skipped>,
}

/// Hardware/OS the benchmark ran on.
#[derive(Serialize, Deserialize)]
pub struct PlatformInfo {
    /// Machine identifier, also the `results/<id>/` directory name.
    pub id: String,
    /// Marketing device name, e.g. `"Pixel 9 Pro"` (mobile drivers set this).
    #[serde(default)]
    pub device_model: Option<String>,
    /// CPU / SoC model, e.g. `"Apple M3 Pro"`, `"Google Tensor G4"`.
    pub cpu_model: Option<String>,
    pub physical_cores: u32,
    pub logical_cores: u32,
    pub os: String,
    #[serde(default)]
    pub os_version: Option<String>,
    pub arch: String,
}

/// The parameters the run was executed with.
#[derive(Serialize, Deserialize)]
pub struct ReportConfig {
    pub sizes_bytes: Vec<u64>,
    pub concurrency_levels: Vec<u32>,
    pub warmup_ms: u64,
    pub sample_count: u32,
}

/// Which implementation ran for an algorithm, and how.
#[derive(Serialize, Deserialize)]
pub struct AlgorithmRun {
    pub name: String,
    #[serde(rename = "crate")]
    pub crate_name: String,
    pub crate_version: String,
    /// Dedicated ISA features the implementation used on this device.
    pub hw_features_used: Vec<String>,
}

/// One measured (algorithm, size, thread-count) cell.
#[derive(Serialize, Deserialize, Clone)]
pub struct ResultRow {
    pub algorithm: String,
    pub size_bytes: u64,
    /// Threads involved: independent streams for single-stream algorithms, or
    /// internal pool size for internally-parallel ones.
    pub threads: u32,
    pub mean_ns: f64,
    pub median_ns: f64,
    pub stddev_ns: f64,
    pub ci_lower_ns: f64,
    pub ci_upper_ns: f64,
    /// Bytes hashed per measured unit (`size × threads` for single-stream
    /// algorithms, `size` for internally-parallel ones).
    pub bytes_per_unit: u64,
    /// Bytes hashed per second (`bytes_per_unit / mean`).
    pub throughput_bps: f64,
    pub samples: u32,
}

/// A catalogue entry that could not run on this target.
#[derive(Serialize, Deserialize, Clone)]
pub struct Skipped {
    pub algorithm: String,
    pub reason: String,
}
