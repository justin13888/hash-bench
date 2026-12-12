//! The `hash-bench` command line, shared by the desktop binary and the iOS
//! runner app (via `mobile/ios/ffi`).

use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::{Args, Parser, Subcommand};

use crate::bench::{BenchConfig, run_benchmarks};
use crate::metadata::metadata_report;
use crate::provenance::BuildInfo;
use crate::verify::{Expectations, format_cell, verify_dir, verify_file};

/// Default input sizes: 64 B, 256 B, 1 KiB, 10 MiB, 100 MiB.
const DEFAULT_SIZES: [u64; 5] = [64, 256, 1024, 10 * 1024 * 1024, 100 * 1024 * 1024];

#[derive(Parser)]
#[command(
    name = "hash-bench",
    version,
    about = "Benchmark hashing algorithms in Rust"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the benchmark suite and write a results JSON report.
    Run(RunArgs),
    /// Write the algorithm metadata catalogue as JSON.
    Metadata(MetadataArgs),
    /// Verify results files: provenance, comparability with HEAD, completeness.
    Verify(VerifyArgs),
    /// Print the build provenance of this binary as JSON.
    BuildInfo,
}

#[derive(Args)]
struct RunArgs {
    /// Identifier for the machine under test (becomes the platform id).
    #[arg(long)]
    machine_id: String,
    /// Output path (default: results/<machine-id>/results.json).
    #[arg(long)]
    output: Option<PathBuf>,
    /// Case-insensitive substring filter on algorithm names (exploration only;
    /// filtered reports do not pass `verify`).
    #[arg(long)]
    filter: Option<String>,
    /// Comma-separated input sizes in bytes (default: 64,256,1024,10MiB,100MiB).
    #[arg(long, value_delimiter = ',')]
    sizes: Option<Vec<u64>>,
    /// Comma-separated concurrency levels (default: 1, physical, logical cores).
    #[arg(long, value_delimiter = ',')]
    concurrency: Option<Vec<usize>>,
    /// Samples collected per measured cell.
    #[arg(long, default_value_t = 30)]
    sample_count: usize,
    /// Warm-up duration per measured cell, in milliseconds.
    #[arg(long, default_value_t = 3000)]
    warmup: u64,
    /// CPU / SoC model recorded in the report (auto-detected on desktop).
    #[arg(long)]
    cpu_model: Option<String>,
    /// Marketing device name recorded in the report (mobile).
    #[arg(long)]
    device_model: Option<String>,
    /// OS version recorded in the report (mobile).
    #[arg(long)]
    os_version: Option<String>,
    /// Run even if this binary was built from a dirty tree / unknown commit /
    /// non-release profile. Such reports are rejected by `verify`.
    #[arg(long)]
    allow_dirty: bool,
}

#[derive(Args)]
struct MetadataArgs {
    /// Output path (default: stdout).
    #[arg(long)]
    output: Option<PathBuf>,
}

#[derive(Args)]
struct VerifyArgs {
    /// Directory of per-machine results to verify (default: results/).
    #[arg(long, default_value = "results")]
    dir: PathBuf,
    /// Verify a single results file instead of a directory.
    #[arg(long, conflicts_with = "dir")]
    file: Option<PathBuf>,
    /// Git repository used for the commit-ancestry check (default: cwd).
    #[arg(long, default_value = ".")]
    repo: PathBuf,
}

/// Run the CLI with the given arguments (including `argv[0]`) and return the
/// process exit code.
pub fn main_with_args<I, T>(args: I) -> i32
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            return if e.use_stderr() { 2 } else { 0 };
        }
    };
    let result = match cli.command {
        Command::Run(args) => run(args),
        Command::Metadata(args) => metadata(args),
        Command::Verify(args) => verify(args),
        Command::BuildInfo => serde_json::to_string_pretty(&BuildInfo::current())
            .map(|s| println!("{s}"))
            .map_err(|e| e.to_string()),
    };
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: {e}");
            1
        }
    }
}

/// Default concurrency levels: 1, physical cores, logical cores (deduplicated).
fn default_concurrency() -> Vec<usize> {
    let mut levels = vec![1, num_cpus::get_physical(), num_cpus::get()];
    levels.sort_unstable();
    levels.dedup();
    levels
}

/// Write `contents` to `path`, creating parent directories.
fn write_file(path: &Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, contents)
}

fn run(args: RunArgs) -> Result<(), String> {
    let build = BuildInfo::current();
    if let Some(why) = build.unpublishable_reason() {
        if args.allow_dirty {
            eprintln!("warning: {why}; this report will not pass `verify`");
        } else {
            return Err(format!(
                "refusing to benchmark: {why}. Commit your changes and rebuild, \
                 or pass --allow-dirty for a throwaway run"
            ));
        }
    }

    let sizes: Vec<usize> = args
        .sizes
        .unwrap_or_else(|| DEFAULT_SIZES.to_vec())
        .into_iter()
        .map(|s| s as usize)
        .collect();
    let cfg = BenchConfig {
        machine_id: args.machine_id.clone(),
        cpu_model: args.cpu_model,
        device_model: args.device_model,
        os_version: args.os_version,
        sizes,
        concurrency: args.concurrency.unwrap_or_else(default_concurrency),
        sample_count: args.sample_count,
        warmup: Duration::from_millis(args.warmup),
        filter: args.filter,
    };

    let report = run_benchmarks(&cfg);
    let json = serde_json::to_string_pretty(&report)
        .map_err(|e| format!("failed to serialize report: {e}"))?;
    let output = args
        .output
        .unwrap_or_else(|| PathBuf::from(format!("results/{}/results.json", args.machine_id)));
    write_file(&output, &json).map_err(|e| format!("failed to write {}: {e}", output.display()))?;
    eprintln!(
        "Wrote {} result rows to {}",
        report.results.len(),
        output.display()
    );
    Ok(())
}

fn metadata(args: MetadataArgs) -> Result<(), String> {
    let report = metadata_report();
    let json = serde_json::to_string_pretty(&report)
        .map_err(|e| format!("failed to serialize metadata: {e}"))?;
    match args.output {
        Some(path) => {
            write_file(&path, &format!("{json}\n"))
                .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
            eprintln!(
                "Wrote metadata for {} algorithm(s) to {}",
                report.algorithms.len(),
                path.display()
            );
        }
        None => println!("{json}"),
    }
    Ok(())
}

fn verify(args: VerifyArgs) -> Result<(), String> {
    let exp = Expectations::current(args.repo.clone());
    let reports = match &args.file {
        Some(f) => vec![verify_file(f, &exp)?],
        None => verify_dir(&args.dir, &exp)?,
    };
    if reports.is_empty() {
        eprintln!(
            "warning: no results files found under {}",
            args.dir.display()
        );
        return Ok(());
    }

    let mut failed = 0;
    for r in &reports {
        println!("\n{} ({})", r.platform_id, r.path.display());
        println!(
            "  {} expected cells, {} found",
            r.expected_cells, r.found_cells
        );
        if r.is_ok() {
            println!("  OK");
            continue;
        }
        failed += 1;
        let section = |title: &str, items: &[String]| {
            if !items.is_empty() {
                println!("  {title} ({}):", items.len());
                for i in items {
                    println!("    {i}");
                }
            }
        };
        section("PROVENANCE", &r.provenance);
        section("STALE — re-run this machine", &r.stale);
        section("CATALOGUE", &r.catalogue);
        section(
            "MISSING",
            &r.missing.iter().map(format_cell).collect::<Vec<_>>(),
        );
        section(
            "DUPLICATE",
            &r.duplicates
                .iter()
                .map(|(c, n)| format!("{} (×{n})", format_cell(c)))
                .collect::<Vec<_>>(),
        );
        section(
            "INCONSISTENT (undeclared algorithm/size/thread count)",
            &r.inconsistent.iter().map(format_cell).collect::<Vec<_>>(),
        );
    }

    if failed > 0 {
        Err(format!(
            "{failed} of {} results file(s) failed verification",
            reports.len()
        ))
    } else {
        eprintln!("\nAll {} results file(s) verified.", reports.len());
        Ok(())
    }
}
