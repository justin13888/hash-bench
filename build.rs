//! Build-time provenance capture (std only — no build dependencies).
//!
//! Emits `HB_*` compile-time environment variables consumed by
//! `src/provenance.rs`, and generates `$OUT_DIR/crate_versions.rs` from
//! `Cargo.lock` so every report records the exact version of each hash crate.
//!
//! `HB_GIT_DIRTY` is scoped to the *build inputs* below, so writing a fresh
//! `results/` file does not mark the next build dirty.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Paths whose uncommitted changes would make a build differ from its commit.
const BUILD_INPUTS: &[&str] = &[
    "src",
    "build.rs",
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    ".cargo",
    "mobile",
];

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    // ── git ──────────────────────────────────────────────────────────────────
    let commit = git(&root, &["rev-parse", "HEAD"]).unwrap_or_else(|| "unknown".into());
    let mut status_args = vec!["status", "--porcelain", "--untracked-files=normal", "--"];
    status_args.extend_from_slice(BUILD_INPUTS);
    let dirty = match git(&root, &status_args) {
        Some(s) => !s.is_empty(),
        None => true, // no git → cannot prove cleanliness
    };
    println!("cargo:rustc-env=HB_GIT_COMMIT={commit}");
    println!("cargo:rustc-env=HB_GIT_DIRTY={dirty}");

    // Re-run when HEAD moves, the index changes, or any build input changes.
    for p in ["HEAD", "index"] {
        if let Some(path) = git(&root, &["rev-parse", "--git-path", p]) {
            println!("cargo:rerun-if-changed={}", root.join(path).display());
        }
    }
    if let Some(head_ref) = git(&root, &["symbolic-ref", "-q", "HEAD"])
        && let Some(path) = git(&root, &["rev-parse", "--git-path", &head_ref])
    {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    // (Missing paths would force a re-run on every build, so skip them.)
    for p in BUILD_INPUTS
        .iter()
        .map(|p| root.join(p))
        .filter(|p| p.exists())
    {
        println!("cargo:rerun-if-changed={}", p.display());
    }

    // ── toolchain / target ───────────────────────────────────────────────────
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let rustc_version = Command::new(&rustc)
        .arg("-V")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=HB_RUSTC_VERSION={rustc_version}");
    println!("cargo:rustc-env=HB_TARGET={}", env::var("TARGET").unwrap());
    println!(
        "cargo:rustc-env=HB_PROFILE={}",
        env::var("PROFILE").unwrap()
    );
    // CARGO_ENCODED_RUSTFLAGS separates flags with 0x1f; re-join with spaces.
    let rustflags = env::var("CARGO_ENCODED_RUSTFLAGS")
        .unwrap_or_default()
        .replace('\u{1f}', " ");
    println!("cargo:rustc-env=HB_RUSTFLAGS={rustflags}");
    println!(
        "cargo:rustc-env=HB_TARGET_FEATURES={}",
        env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default()
    );

    // ── crate versions from Cargo.lock ───────────────────────────────────────
    // The lockfile lives at the workspace root, which is this package's root.
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap_or_default();
    let mut entries = Vec::new();
    let mut name: Option<String> = None;
    for line in lock.lines() {
        let line = line.trim();
        if line == "[[package]]" {
            name = None;
        } else if let Some(v) = line.strip_prefix("name = ") {
            name = Some(v.trim_matches('"').to_string());
        } else if let (Some(v), Some(n)) = (line.strip_prefix("version = "), name.take()) {
            entries.push((n, v.trim_matches('"').to_string()));
        }
    }
    let mut src = String::from(
        "/// `(crate, version)` for every package in `Cargo.lock` at build time.\n\
         pub static CRATE_VERSIONS: &[(&str, &str)] = &[\n",
    );
    for (n, v) in &entries {
        src.push_str(&format!("    ({n:?}, {v:?}),\n"));
    }
    src.push_str("];\n");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("crate_versions.rs");
    fs::write(out, src).unwrap();
}
