import type { BenchmarkResult, Metric } from "../types";

/** The plotted value of a row: throughput (B/s) or mean latency (ns/unit). */
export function metricValue(row: BenchmarkResult, metric: Metric): number {
	return metric === "throughput" ? row.throughput_bps : row.mean_ns;
}

/**
 * Throughput- or latency-axis CI bounds for a single row.
 *
 * For throughput, the CI on latency is inverted: a lower latency bound
 * yields a higher throughput bound and vice versa. The numerator is
 * `bytes_per_unit` (bytes hashed per measured unit, i.e. `size × threads`
 * for single-stream algorithms), the same one `throughput_bps` uses — using
 * `size_bytes` would put the interval `threads`× below the bar.
 */
export function ciBounds(
	row: BenchmarkResult,
	metric: Metric,
): [number, number] {
	if (metric === "throughput") {
		const lo = row.bytes_per_unit / (row.ci_upper_ns * 1e-9);
		const hi =
			row.ci_lower_ns > 0
				? row.bytes_per_unit / (row.ci_lower_ns * 1e-9)
				: row.throughput_bps;
		return [lo, hi];
	}
	return [row.ci_lower_ns, row.ci_upper_ns];
}

/**
 * A cell is "noisy" when its 95% CI spans more than this fraction of the
 * median. Typical cells span 1–5%; the noisy ones are mostly tiny inputs
 * hashed on every core, where thread wake-up jitter dominates.
 */
export const NOISY_CI_SPREAD = 0.25;

/** Width of the 95% CI relative to the median latency. */
export function ciSpread(row: BenchmarkResult): number {
	return row.median_ns > 0
		? (row.ci_upper_ns - row.ci_lower_ns) / row.median_ns
		: 0;
}

export function isNoisy(row: BenchmarkResult): boolean {
	return ciSpread(row) > NOISY_CI_SPREAD;
}

/**
 * CI ends used to *fit the axis*, capped at ×/÷1.5 of the plotted value so
 * one very wide interval cannot squash every other bar. The drawn whisker
 * is clipped at the axis edge; tooltips and the table show the full CI.
 */
export function axisCiBounds(
	row: BenchmarkResult,
	metric: Metric,
): [number, number] {
	const v = metricValue(row, metric);
	const [lo, hi] = ciBounds(row, metric);
	return [Math.max(lo, v / 1.5), Math.min(hi, v * 1.5)];
}

function overlaps(a: [number, number], b: [number, number]): boolean {
	return Math.max(a[0], b[0]) <= Math.min(a[1], b[1]);
}

/**
 * Group rows whose 95% CIs overlap on the chosen metric. Inputs are assumed
 * to be sorted in the user's display order (best first); tiers are formed by
 * walking adjacent rows and breaking when the next CI no longer overlaps the
 * previous one. Returns the rank (1-based) for each input row in order.
 *
 * Adjacency-based, not transitive-closure: avoids chaining wildly different
 * rows through a long overlap chain.
 */
export function adjacencyTierRanks(
	sortedRows: BenchmarkResult[],
	metric: Metric,
): number[] {
	if (sortedRows.length === 0) return [];

	const ranks: number[] = new Array(sortedRows.length);
	let tier = 1;
	ranks[0] = tier;
	let prev = ciBounds(sortedRows[0], metric);

	for (let i = 1; i < sortedRows.length; i++) {
		const cur = ciBounds(sortedRows[i], metric);
		if (!overlaps(prev, cur)) {
			tier += 1;
		}
		ranks[i] = tier;
		prev = cur;
	}

	return ranks;
}
