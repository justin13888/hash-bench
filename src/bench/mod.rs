//! The benchmark engine: drives every enabled algorithm across the configured
//! input sizes and concurrency levels and produces a [`Report`].

pub mod harness;
pub mod report;

use std::hint::black_box;
use std::io::IsTerminal;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use owo_colors::OwoColorize;
use rand::{RngExt, SeedableRng};
use rayon::ThreadPool;
use rayon::prelude::*;

use crate::provenance::{BuildInfo, crate_version};
use crate::registry::{Algorithm, Runner};
use harness::{HarnessConfig, measure_interleaved};
use report::{AlgorithmRun, PlatformInfo, Report, ReportConfig, ResultRow, Skipped};

/// Version of the measurement methodology. Results with a different value
/// are not comparable and are rejected by `verify`.
///
/// **Bump this** whenever a change alters what a number means: the harness
/// (calibration, warm-up, statistics), input generation, how concurrency is
/// applied, or how throughput is derived. Pure refactors don't need a bump.
///
/// History: 1 = each cell sampled in one block; 2 = algorithms sampled
/// round-robin within each (size, threads) group.
pub const METHODOLOGY_VERSION: u32 = 2;

/// Fixed seed for reproducible benchmark data across runs and platforms.
const RNG_SEED: u64 = 0xDEAD_BEEF_CAFE_BABE;

/// Parameters for a benchmark run.
pub struct BenchConfig {
    /// Identifier for the machine under test (becomes the platform `id`).
    pub machine_id: String,
    /// Optional human-readable CPU / SoC model (auto-detected when `None`).
    pub cpu_model: Option<String>,
    /// Optional marketing device name (mobile).
    pub device_model: Option<String>,
    /// Optional OS version string (mobile).
    pub os_version: Option<String>,
    /// Input sizes in bytes.
    pub sizes: Vec<usize>,
    /// Concurrency levels (thread counts) to sample.
    pub concurrency: Vec<usize>,
    /// Samples collected per measured cell.
    pub sample_count: usize,
    /// Warm-up duration per measured cell.
    pub warmup: Duration,
    /// Optional case-insensitive substring filter on algorithm names.
    pub filter: Option<String>,
}

/// Generate deterministic input data of `size` bytes.
fn generate_data(size: usize) -> Vec<u8> {
    let mut data = vec![0u8; size];
    let mut rng = rand::rngs::StdRng::seed_from_u64(RNG_SEED);
    rng.fill(&mut data[..]);
    data
}

/// Build a rayon pool with a fixed thread count.
fn build_pool(threads: usize) -> ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads.max(1))
        .build()
        .expect("failed to build rayon thread pool")
}

/// Bytes processed by one measured unit of `alg` at the given concurrency.
fn bytes_per_unit(runner: Runner, size: usize, concurrency: usize) -> u64 {
    match runner {
        // Single-stream: a unit hashes `concurrency` independent buffers.
        Runner::SingleStream(_) => size as u64 * concurrency as u64,
        // Internally parallel: a unit hashes one buffer across `concurrency` threads.
        Runner::ParallelStream(_) => size as u64,
    }
}

/// The timed unit for one (algorithm, size, concurrency) cell.
fn cell_unit<'a>(
    runner: Runner,
    data: &'a [u8],
    concurrency: usize,
    pool: &'a ThreadPool,
) -> Box<dyn FnMut() + 'a> {
    match runner {
        Runner::SingleStream(f) if concurrency <= 1 => Box::new(move || f(black_box(data))),
        Runner::SingleStream(f) => Box::new(move || {
            pool.install(|| {
                (0..concurrency)
                    .into_par_iter()
                    .for_each(|_| f(black_box(data)));
            });
        }),
        Runner::ParallelStream(f) => Box::new(move || f(black_box(data), pool)),
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Run the full benchmark matrix and return a standardized report.
///
/// `filter` keeps only algorithms whose name contains the given substring
/// (case-insensitive); filtered runs are fine for exploration but will not
/// pass `verify`.
pub fn run_benchmarks(cfg: &BenchConfig) -> Report {
    let started_at_unix_ms = now_ms();
    let filter = cfg.filter.as_ref().map(|f| f.to_lowercase());
    let catalogue: Vec<Algorithm> = crate::registry()
        .into_iter()
        .filter(|a| match &filter {
            Some(f) => a.name.to_lowercase().contains(f),
            None => true,
        })
        .collect();

    let (runnable, unavailable): (Vec<Algorithm>, Vec<Algorithm>) =
        catalogue.into_iter().partition(|a| a.runner.is_some());
    let skipped: Vec<Skipped> = unavailable
        .iter()
        .map(|a| Skipped {
            algorithm: a.name.to_string(),
            reason: format!(
                "not compiled for this target: requires {}",
                a.requires.unwrap_or("?")
            ),
        })
        .collect();
    let algorithms: Vec<AlgorithmRun> = runnable
        .iter()
        .map(|a| AlgorithmRun {
            name: a.name.to_string(),
            crate_name: a.crate_name.to_string(),
            crate_version: crate_version(a.crate_name).unwrap_or("unknown").to_string(),
            hw_features_used: a.hw_features_used().into_iter().map(String::from).collect(),
        })
        .collect();

    let datasets: Vec<(usize, Vec<u8>)> = cfg
        .sizes
        .iter()
        .map(|&size| (size, generate_data(size)))
        .collect();

    let harness = HarnessConfig {
        warmup: cfg.warmup,
        sample_count: cfg.sample_count,
    };

    let total_cells = cfg.concurrency.len() * datasets.len() * runnable.len();
    let total_groups = cfg.concurrency.len() * datasets.len();
    eprintln!(
        "Benchmarking {} algorithm(s) × {} size(s) × {} concurrency level(s) = {} cells",
        runnable.len(),
        datasets.len(),
        cfg.concurrency.len(),
        total_cells,
    );
    eprintln!("Algorithms are sampled round-robin within each (size, threads) group.");
    print_notices(&skipped, &algorithms);

    let mut results: Vec<ResultRow> = Vec::new();
    let mut group = 0usize;
    for &concurrency in &cfg.concurrency {
        let pool = build_pool(concurrency);
        for (size, data) in &datasets {
            group += 1;
            let runners: Vec<Runner> = runnable
                .iter()
                .map(|a| a.runner.expect("partitioned on runner.is_some()"))
                .collect();
            let mut units: Vec<Box<dyn FnMut() + '_>> = runners
                .iter()
                .map(|&r| cell_unit(r, data, concurrency, &pool))
                .collect();
            eprintln!(
                "[{group}/{total_groups}] {size} B, {concurrency} thread(s): calibrating and warming up {} algorithm(s)",
                units.len(),
            );
            let stats = measure_interleaved(&harness, &mut units, |round| {
                if round % 5 == 0 || round == cfg.sample_count {
                    eprintln!(
                        "[{group}/{total_groups}] {size} B, {concurrency} thread(s): round {round}/{}",
                        cfg.sample_count
                    );
                }
            });
            drop(units);
            for ((alg, &runner), stats) in runnable.iter().zip(&runners).zip(stats) {
                let bytes = bytes_per_unit(runner, *size, concurrency);
                let throughput_bps = if stats.mean_ns > 0.0 {
                    bytes as f64 / (stats.mean_ns * 1e-9)
                } else {
                    0.0
                };
                results.push(ResultRow {
                    algorithm: alg.name.to_string(),
                    size_bytes: *size as u64,
                    threads: concurrency as u32,
                    mean_ns: stats.mean_ns,
                    median_ns: stats.median_ns,
                    stddev_ns: stats.stddev_ns,
                    ci_lower_ns: stats.ci_lower_ns,
                    ci_upper_ns: stats.ci_upper_ns,
                    bytes_per_unit: bytes,
                    throughput_bps,
                    samples: stats.samples as u32,
                });
            }
        }
    }

    Report {
        schema_version: report::SCHEMA_VERSION,
        methodology_version: METHODOLOGY_VERSION,
        started_at_unix_ms,
        finished_at_unix_ms: now_ms(),
        build: BuildInfo::current(),
        platform: PlatformInfo {
            id: cfg.machine_id.clone(),
            device_model: cfg.device_model.clone(),
            cpu_model: cfg
                .cpu_model
                .clone()
                .or_else(crate::platform::detect_cpu_model),
            physical_cores: num_cpus::get_physical() as u32,
            logical_cores: num_cpus::get() as u32,
            os: std::env::consts::OS.to_string(),
            os_version: cfg.os_version.clone(),
            arch: std::env::consts::ARCH.to_string(),
        },
        config: ReportConfig {
            sizes_bytes: cfg.sizes.iter().map(|&s| s as u64).collect(),
            concurrency_levels: cfg.concurrency.iter().map(|&c| c as u32).collect(),
            warmup_ms: cfg.warmup.as_millis() as u64,
            sample_count: cfg.sample_count as u32,
        },
        algorithms,
        results,
        skipped,
    }
}

/// Print skipped algorithms and the HW features each implementation will use.
/// Plain text when stderr isn't a TTY (CI logs, pipes) so grep stays clean.
fn print_notices(skipped: &[Skipped], algorithms: &[AlgorithmRun]) {
    let color = std::io::stderr().is_terminal();
    for s in skipped {
        if color {
            eprintln!(
                "{} {} — {}",
                "[SKIPPED]".bright_yellow().bold(),
                s.algorithm.bright_yellow().bold(),
                s.reason
            );
        } else {
            eprintln!("[SKIPPED] {} — {}", s.algorithm, s.reason);
        }
    }
    for a in algorithms.iter().filter(|a| !a.hw_features_used.is_empty()) {
        let tag = "[HW]";
        let line = format!(
            "{} ({} {}) uses {}",
            a.name,
            a.crate_name,
            a.crate_version,
            a.hw_features_used.join(", ")
        );
        if color {
            eprintln!("{} {line}", tag.bright_green().bold());
        } else {
            eprintln!("{tag} {line}");
        }
    }
}
