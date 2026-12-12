//! Verification of committed `results/<id>/results.json` reports.
//!
//! Three classes of check, all **host-independent** (no runtime CPU
//! detection is involved, so CI on x86 can verify an iPhone result):
//!
//! 1. **Provenance** — the report was built in `release` from a clean tree,
//!    from a commit that exists in this repository's history (an ancestor of
//!    `HEAD`).
//! 2. **Comparability (strict)** — same `methodology_version`, same `rustc`,
//!    and for every algorithm the same crate *and* crate version as the
//!    current `Cargo.lock`. Anything else is stale and must be re-run.
//! 3. **Completeness** — `algorithms ∪ skipped` is exactly the catalogue;
//!    only algorithms with a compile-time requirement may be skipped; and
//!    results are exactly `algorithms × sizes × threads`, once each.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::bench::METHODOLOGY_VERSION;
use crate::bench::report::{Report, SCHEMA_VERSION};
use crate::provenance::{RUSTC_VERSION, crate_version};

/// One catalogue entry as `verify` sees it.
#[derive(Clone)]
pub struct Expected {
    pub name: String,
    pub crate_name: String,
    pub crate_version: Option<String>,
    /// Whether the algorithm has a compile-time requirement (may be skipped).
    pub conditional: bool,
}

/// Commit-ancestry check: `Ok(true)` if the commit is an ancestor of `HEAD`.
pub type AncestryCheck = Box<dyn Fn(&str) -> Result<bool, String>>;

/// What every report is checked against: the state of `HEAD`.
pub struct Expectations {
    pub catalogue: Vec<Expected>,
    pub rustc: String,
    pub methodology_version: u32,
    pub is_ancestor: AncestryCheck,
}

impl Expectations {
    /// Expectations derived from this binary (= the current checkout).
    pub fn current(repo: PathBuf) -> Self {
        let catalogue = crate::registry()
            .into_iter()
            .map(|a| Expected {
                name: a.name.to_string(),
                crate_name: a.crate_name.to_string(),
                crate_version: crate_version(a.crate_name).map(str::to_string),
                conditional: a.requires.is_some(),
            })
            .collect();
        Self {
            catalogue,
            rustc: RUSTC_VERSION.to_string(),
            methodology_version: METHODOLOGY_VERSION,
            is_ancestor: Box::new(move |commit| git_is_ancestor(&repo, commit)),
        }
    }
}

fn git_is_ancestor(repo: &Path, commit: &str) -> Result<bool, String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["merge-base", "--is-ancestor", commit, "HEAD"])
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!(
            "git merge-base failed (shallow clone? unknown commit?): {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

/// An `(algorithm, size_bytes, threads)` coordinate.
pub type Cell = (String, u64, u32);

/// Verification outcome for a single results file.
#[derive(Default)]
pub struct FileReport {
    pub path: PathBuf,
    pub platform_id: String,
    /// Provenance problems (dirty build, unknown commit, …).
    pub provenance: Vec<String>,
    /// Comparability problems — the file must be re-run.
    pub stale: Vec<String>,
    /// Catalogue mismatches (missing / unknown / illegally skipped algorithms).
    pub catalogue: Vec<String>,
    pub expected_cells: usize,
    pub found_cells: usize,
    pub missing: Vec<Cell>,
    pub duplicates: Vec<(Cell, usize)>,
    /// Rows for algorithms not declared in the file's `algorithms` list, or
    /// with a size/thread count not declared in its `config`.
    pub inconsistent: Vec<Cell>,
}

impl FileReport {
    pub fn is_ok(&self) -> bool {
        self.provenance.is_empty()
            && self.stale.is_empty()
            && self.catalogue.is_empty()
            && self.missing.is_empty()
            && self.duplicates.is_empty()
            && self.inconsistent.is_empty()
    }
}

/// Check one parsed report against `exp`.
pub fn check(path: PathBuf, r: &Report, exp: &Expectations) -> FileReport {
    let mut fr = FileReport {
        path,
        platform_id: r.platform.id.clone(),
        ..Default::default()
    };

    // ── 1. provenance ────────────────────────────────────────────────────────
    let b = &r.build;
    if let Some(why) = b.unpublishable_reason() {
        fr.provenance.push(why);
    } else {
        match (exp.is_ancestor)(&b.git_commit) {
            Ok(true) => {}
            Ok(false) => fr.provenance.push(format!(
                "commit {} is not an ancestor of HEAD (unpushed, rebased away, or from a fork?)",
                b.git_commit
            )),
            Err(e) => fr.provenance.push(e),
        }
    }

    // ── 2. comparability ─────────────────────────────────────────────────────
    if r.methodology_version != exp.methodology_version {
        fr.stale.push(format!(
            "methodology_version {} ≠ current {}",
            r.methodology_version, exp.methodology_version
        ));
    }
    if b.rustc != exp.rustc {
        fr.stale
            .push(format!("rustc `{}` ≠ current `{}`", b.rustc, exp.rustc));
    }
    let by_name: BTreeMap<&str, &Expected> =
        exp.catalogue.iter().map(|e| (e.name.as_str(), e)).collect();
    for a in &r.algorithms {
        let Some(e) = by_name.get(a.name.as_str()) else {
            continue; // reported under catalogue below
        };
        if a.crate_name != e.crate_name {
            fr.stale.push(format!(
                "{}: implemented by `{}`, now `{}`",
                a.name, a.crate_name, e.crate_name
            ));
        } else if Some(&a.crate_version) != e.crate_version.as_ref() {
            fr.stale.push(format!(
                "{}: {} {} ≠ current {}",
                a.name,
                a.crate_name,
                a.crate_version,
                e.crate_version.as_deref().unwrap_or("(not in Cargo.lock)")
            ));
        }
    }

    // ── 3a. catalogue coverage ───────────────────────────────────────────────
    let ran: BTreeSet<&str> = r.algorithms.iter().map(|a| a.name.as_str()).collect();
    let skipped: BTreeSet<&str> = r.skipped.iter().map(|s| s.algorithm.as_str()).collect();
    for name in ran.intersection(&skipped) {
        fr.catalogue
            .push(format!("{name}: listed as both run and skipped"));
    }
    for name in ran.union(&skipped) {
        match by_name.get(name) {
            None => fr.catalogue.push(format!(
                "{name}: not in the catalogue (removed or renamed?)"
            )),
            Some(e) if skipped.contains(name) && !e.conditional => fr.catalogue.push(format!(
                "{name}: skipped, but it has no compile-time requirement and must run everywhere"
            )),
            Some(_) => {}
        }
    }
    for e in &exp.catalogue {
        if !ran.contains(e.name.as_str()) && !skipped.contains(e.name.as_str()) {
            fr.catalogue.push(format!(
                "{}: missing (new algorithm? re-run this machine)",
                e.name
            ));
        }
    }

    // ── 3b. result matrix ────────────────────────────────────────────────────
    let mut expected: BTreeSet<Cell> = BTreeSet::new();
    for name in &ran {
        for &size in &r.config.sizes_bytes {
            for &threads in &r.config.concurrency_levels {
                expected.insert((name.to_string(), size, threads));
            }
        }
    }
    let mut seen: BTreeMap<Cell, usize> = BTreeMap::new();
    for row in &r.results {
        let cell = (row.algorithm.clone(), row.size_bytes, row.threads);
        if !expected.contains(&cell) {
            fr.inconsistent.push(cell.clone());
        }
        *seen.entry(cell).or_insert(0) += 1;
    }
    fr.expected_cells = expected.len();
    fr.found_cells = r.results.len();
    fr.missing = expected
        .into_iter()
        .filter(|c| !seen.contains_key(c))
        .collect();
    fr.duplicates = seen.into_iter().filter(|(_, n)| *n > 1).collect();
    fr.inconsistent.sort();
    fr
}

/// Verify a single `results.json`.
pub fn verify_file(path: &Path, exp: &Expectations) -> Result<FileReport, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let version = serde_json::from_str::<serde_json::Value>(&text)
        .map_err(|e| format!("failed to parse {}: {e}", path.display()))?
        .get("schema_version")
        .and_then(|v| v.as_u64());
    if version != Some(SCHEMA_VERSION as u64) {
        return Err(format!(
            "{}: schema_version {version:?} ≠ {SCHEMA_VERSION}; re-run this machine",
            path.display()
        ));
    }
    let report: Report = serde_json::from_str(&text)
        .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
    Ok(check(path.to_path_buf(), &report, exp))
}

/// Verify every `<id>/results.json` directly under `dir`. A missing or empty
/// directory yields an empty `Vec`.
pub fn verify_dir(dir: &Path, exp: &Expectations) -> Result<Vec<FileReport>, String> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("failed to read {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    entries.sort();

    let mut reports = Vec::new();
    for subdir in entries {
        let file = subdir.join("results.json");
        if file.is_file() {
            reports.push(verify_file(&file, exp)?);
        }
    }
    Ok(reports)
}

/// Human-readable binary size label, e.g. `1024` → `"1 KiB"`.
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value.fract() == 0.0 {
        format!("{} {}", value as u64, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Render a cell as `"<algorithm> @ <size>, <n> thread(s)"`.
pub fn format_cell(cell: &Cell) -> String {
    let (alg, size, threads) = cell;
    let plural = if *threads == 1 { "thread" } else { "threads" };
    format!("{alg} @ {}, {threads} {plural}", human_size(*size))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench::report::{AlgorithmRun, PlatformInfo, ReportConfig, ResultRow, Skipped};
    use crate::provenance::BuildInfo;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    fn exp() -> Expectations {
        let e = |name: &str, conditional| Expected {
            name: name.into(),
            crate_name: "c".into(),
            crate_version: Some("1.0.0".into()),
            conditional,
        };
        Expectations {
            catalogue: vec![e("A", false), e("B", false), e("G", true)],
            rustc: "rustc 1.0.0".into(),
            methodology_version: 1,
            is_ancestor: Box::new(|c| Ok(c == COMMIT)),
        }
    }

    /// A complete, valid report: A and B ran, G skipped.
    fn report() -> Report {
        let sizes = vec![64, 1024];
        let threads = vec![1, 8];
        let mut results = Vec::new();
        for alg in ["A", "B"] {
            for &s in &sizes {
                for &t in &threads {
                    results.push(ResultRow {
                        algorithm: alg.into(),
                        size_bytes: s,
                        threads: t,
                        mean_ns: 1.0,
                        median_ns: 1.0,
                        stddev_ns: 0.0,
                        ci_lower_ns: 1.0,
                        ci_upper_ns: 1.0,
                        bytes_per_unit: s,
                        throughput_bps: 1.0,
                        samples: 1,
                    });
                }
            }
        }
        let run = |name: &str| AlgorithmRun {
            name: name.into(),
            crate_name: "c".into(),
            crate_version: "1.0.0".into(),
            hw_features_used: vec![],
        };
        Report {
            schema_version: SCHEMA_VERSION,
            methodology_version: 1,
            started_at_unix_ms: 0,
            finished_at_unix_ms: 0,
            build: BuildInfo {
                git_commit: COMMIT.into(),
                git_dirty: false,
                rustc: "rustc 1.0.0".into(),
                target: "t".into(),
                profile: "release".into(),
                rustflags: String::new(),
                target_features: vec![],
            },
            platform: PlatformInfo {
                id: "test".into(),
                device_model: None,
                cpu_model: None,
                physical_cores: 1,
                logical_cores: 1,
                os: "os".into(),
                os_version: None,
                arch: "arch".into(),
            },
            config: ReportConfig {
                sizes_bytes: sizes,
                concurrency_levels: threads,
                warmup_ms: 0,
                sample_count: 1,
            },
            algorithms: vec![run("A"), run("B")],
            results,
            skipped: vec![Skipped {
                algorithm: "G".into(),
                reason: "r".into(),
            }],
        }
    }

    fn run(r: &Report) -> FileReport {
        check(PathBuf::from("x"), r, &exp())
    }

    #[test]
    fn complete_report_passes() {
        let fr = run(&report());
        assert!(
            fr.is_ok(),
            "{:?} {:?} {:?}",
            fr.provenance,
            fr.stale,
            fr.catalogue
        );
        assert_eq!(fr.expected_cells, 8);
    }

    #[test]
    fn dirty_build_fails() {
        let mut r = report();
        r.build.git_dirty = true;
        assert_eq!(run(&r).provenance.len(), 1);
    }

    #[test]
    fn unknown_commit_fails() {
        let mut r = report();
        r.build.git_commit = "f".repeat(40);
        assert_eq!(run(&r).provenance.len(), 1);
    }

    #[test]
    fn crate_version_drift_is_stale() {
        let mut r = report();
        r.algorithms[0].crate_version = "0.9.0".into();
        let fr = run(&r);
        assert_eq!(fr.stale.len(), 1, "{:?}", fr.stale);
        assert!(fr.stale[0].contains("0.9.0"));
    }

    #[test]
    fn rustc_or_methodology_drift_is_stale() {
        let mut r = report();
        r.build.rustc = "rustc 0.9.0".into();
        r.methodology_version = 0;
        assert_eq!(run(&r).stale.len(), 2);
    }

    #[test]
    fn missing_cell_fails() {
        let mut r = report();
        r.results.pop();
        assert_eq!(run(&r).missing.len(), 1);
    }

    #[test]
    fn duplicate_cell_fails() {
        let mut r = report();
        r.results.push(r.results[0].clone());
        assert_eq!(run(&r).duplicates.len(), 1);
    }

    #[test]
    fn missing_algorithm_fails() {
        let mut r = report();
        r.algorithms.pop();
        r.results.retain(|row| row.algorithm != "B");
        assert_eq!(run(&r).catalogue.len(), 1);
    }

    #[test]
    fn unconditional_algorithm_cannot_be_skipped() {
        let mut r = report();
        r.algorithms.pop();
        r.results.retain(|row| row.algorithm != "B");
        r.skipped.push(Skipped {
            algorithm: "B".into(),
            reason: "r".into(),
        });
        let fr = run(&r);
        assert_eq!(fr.catalogue.len(), 1, "{:?}", fr.catalogue);
    }

    #[test]
    fn unknown_algorithm_fails() {
        let mut r = report();
        r.skipped.push(Skipped {
            algorithm: "Stale".into(),
            reason: "r".into(),
        });
        assert_eq!(run(&r).catalogue.len(), 1);
    }

    #[test]
    fn row_outside_config_is_inconsistent() {
        let mut r = report();
        let mut row = r.results[0].clone();
        row.size_bytes = 999;
        r.results.push(row);
        assert_eq!(run(&r).inconsistent.len(), 1);
    }
}
