//! Build provenance, captured at compile time by `build.rs`.
//!
//! A results file is only comparable with others if it was produced from a
//! clean, known commit with the same hash-crate versions, compiler, and
//! measurement methodology. Everything needed to check that is embedded in
//! the binary here and written into every report.

use serde::{Deserialize, Serialize};

include!(concat!(env!("OUT_DIR"), "/crate_versions.rs"));

/// Full git commit SHA the binary was built from, or `"unknown"`.
pub const GIT_COMMIT: &str = env!("HB_GIT_COMMIT");
/// Whether any build input (src, Cargo.*, toolchain, mobile/) had uncommitted
/// changes at build time.
pub const GIT_DIRTY: bool = matches!(env!("HB_GIT_DIRTY").as_bytes(), b"true");
/// `rustc -V` of the compiler that built this binary.
pub const RUSTC_VERSION: &str = env!("HB_RUSTC_VERSION");
/// Target triple, e.g. `aarch64-linux-android`.
pub const TARGET: &str = env!("HB_TARGET");
/// Cargo profile (`release` / `debug`).
pub const PROFILE: &str = env!("HB_PROFILE");
/// Effective RUSTFLAGS (space-separated).
pub const RUSTFLAGS: &str = env!("HB_RUSTFLAGS");
/// Comma-separated target features enabled at compile time.
pub const TARGET_FEATURES: &str = env!("HB_TARGET_FEATURES");

/// Locked version of `crate_name`, if it is in `Cargo.lock` exactly once.
pub fn crate_version(crate_name: &str) -> Option<&'static str> {
    let mut found = CRATE_VERSIONS.iter().filter(|(n, _)| *n == crate_name);
    match (found.next(), found.next()) {
        (Some((_, v)), None) => Some(v),
        _ => None,
    }
}

/// How the benchmark binary was built. Serialized into every report.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct BuildInfo {
    pub git_commit: String,
    pub git_dirty: bool,
    pub rustc: String,
    pub target: String,
    pub profile: String,
    pub rustflags: String,
    /// Target features enabled at compile time (sorted).
    pub target_features: Vec<String>,
}

impl BuildInfo {
    /// The build info of the running binary.
    pub fn current() -> Self {
        let mut target_features: Vec<String> = TARGET_FEATURES
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        target_features.sort();
        Self {
            git_commit: GIT_COMMIT.to_string(),
            git_dirty: GIT_DIRTY,
            rustc: RUSTC_VERSION.to_string(),
            target: TARGET.to_string(),
            profile: PROFILE.to_string(),
            rustflags: RUSTFLAGS.to_string(),
            target_features,
        }
    }

    /// Why this build must not produce committed results, if anything.
    pub fn unpublishable_reason(&self) -> Option<String> {
        if self.git_commit == "unknown" {
            Some("not built from a git checkout (commit unknown)".into())
        } else if self.git_dirty {
            Some(format!(
                "built from a dirty tree (uncommitted changes to build inputs at {})",
                &self.git_commit[..12.min(self.git_commit.len())]
            ))
        } else if self.profile != "release" {
            Some(format!(
                "built with the `{}` profile, not `release`",
                self.profile
            ))
        } else {
            None
        }
    }
}
