//! A small wall-clock measurement harness.
//!
//! Replaces Criterion so the benchmark can run from a plain binary on any
//! cross-compiled target. Statistics come from the `average` crate (mean,
//! standard error, median); the 95% confidence interval is the normal
//! approximation `mean ± 1.96 · standard_error`.

use std::time::{Duration, Instant};

use average::{Estimate, Quantile, Variance};

/// Minimum wall time a single timed batch should span; the inner repeat count
/// is auto-calibrated to reach it so per-call timings are not clock-limited.
const MIN_BATCH: Duration = Duration::from_micros(500);

/// Upper bound on the auto-calibrated inner repeat count, so a pathologically
/// fast unit cannot blow up calibration.
const MAX_INNER: u64 = 1 << 26;

/// Tunables for a measurement run.
#[derive(Clone, Copy)]
pub struct HarnessConfig {
    /// How long to spin the unit before collecting samples.
    pub warmup: Duration,
    /// Number of samples to collect.
    pub sample_count: usize,
}

/// Per-call timing statistics, all in nanoseconds.
#[derive(Clone, Copy)]
pub struct Stats {
    pub mean_ns: f64,
    pub median_ns: f64,
    pub stddev_ns: f64,
    pub ci_lower_ns: f64,
    pub ci_upper_ns: f64,
    pub samples: usize,
}

/// Auto-calibrate how many times `unit` must run for a batch to span [`MIN_BATCH`].
fn calibrate(unit: &mut Box<dyn FnMut() + '_>) -> u64 {
    let mut inner: u64 = 1;
    loop {
        let start = Instant::now();
        for _ in 0..inner {
            unit();
        }
        let elapsed = start.elapsed();
        if elapsed >= MIN_BATCH || inner >= MAX_INNER {
            return inner;
        }
        inner = if elapsed.is_zero() {
            inner.saturating_mul(8)
        } else {
            let factor = (MIN_BATCH.as_nanos() / elapsed.as_nanos()) as u64 + 1;
            inner.saturating_mul(factor.max(2))
        }
        .min(MAX_INNER);
    }
}

/// Measure a group of units **interleaved**: calibrate and warm up each, then
/// collect samples round-robin (one timed batch per unit per round, with the
/// starting unit rotated each round). Slow drift in the machine's state —
/// above all thermal throttling on phones — then lands on every unit of the
/// group equally instead of on whichever ran last, so units within a group
/// stay comparable. `on_round` is called after each round (progress).
pub fn measure_interleaved(
    cfg: &HarnessConfig,
    units: &mut [Box<dyn FnMut() + '_>],
    mut on_round: impl FnMut(usize),
) -> Vec<Stats> {
    let inner: Vec<u64> = units.iter_mut().map(calibrate).collect();

    for (unit, &n) in units.iter_mut().zip(&inner) {
        let warm_start = Instant::now();
        while warm_start.elapsed() < cfg.warmup {
            for _ in 0..n {
                unit();
            }
        }
    }

    let count = units.len();
    let mut samples: Vec<Vec<f64>> = vec![Vec::with_capacity(cfg.sample_count); count];
    for round in 0..cfg.sample_count {
        for k in 0..count {
            let i = (k + round) % count;
            let unit = &mut units[i];
            let start = Instant::now();
            for _ in 0..inner[i] {
                unit();
            }
            samples[i].push(start.elapsed().as_nanos() as f64 / inner[i] as f64);
        }
        on_round(round + 1);
    }

    samples.iter().map(|s| summarize(s)).collect()
}

/// Mean, median, standard deviation and normal-approximation 95% CI.
fn summarize(samples: &[f64]) -> Stats {
    let mut variance = Variance::new();
    let mut median = Quantile::new(0.5);
    for &x in samples {
        variance.add(x);
        median.add(x);
    }
    let mean = variance.mean();
    let half = 1.96 * variance.error();
    Stats {
        mean_ns: mean,
        median_ns: median.quantile(),
        stddev_ns: variance.sample_variance().sqrt(),
        ci_lower_ns: (mean - half).max(0.0),
        ci_upper_ns: mean + half,
        samples: samples.len(),
    }
}
