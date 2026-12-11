import type { AlgorithmMeta, CrateFlag, PlatformAlgorithm } from "../types";

export function formatBytes(bps: number): string {
	if (bps >= 1e12) return `${(bps / 1e12).toFixed(2)} TB/s`;
	if (bps >= 1e9) return `${(bps / 1e9).toFixed(2)} GB/s`;
	if (bps >= 1e6) return `${(bps / 1e6).toFixed(2)} MB/s`;
	if (bps >= 1e3) return `${(bps / 1e3).toFixed(2)} KB/s`;
	return `${bps.toFixed(0)} B/s`;
}

export function formatNs(ns: number): string {
	if (ns >= 1e9) return `${(ns / 1e9).toFixed(3)} s`;
	if (ns >= 1e6) return `${(ns / 1e6).toFixed(3)} ms`;
	if (ns >= 1e3) return `${(ns / 1e3).toFixed(3)} \u00B5s`;
	return `${ns.toFixed(1)} ns`;
}

export function formatValue(
	value: number,
	metric: "throughput" | "latency",
): string {
	return metric === "throughput" ? formatBytes(value) : formatNs(value);
}

export function formatDateTime(unixMs: number): string {
	return new Date(unixMs).toLocaleString();
}

export function escapeHtml(s: string): string {
	return s
		.replace(/&/g, "&amp;")
		.replace(/</g, "&lt;")
		.replace(/>/g, "&gt;")
		.replace(/"/g, "&quot;");
}

/** `crate@version` as measured on one device, e.g. `sha2@0.11.3`. */
export function crateLabel(impl: PlatformAlgorithm | undefined): string | null {
	return impl ? `${impl.crate}@${impl.crate_version}` : null;
}

/**
 * Crate health flags describe the *Rust crate* that was benchmarked, not the
 * algorithm (thresholds: see README "Implementation choices").
 */
export const CRATE_FLAG_DESCRIPTIONS: Record<CrateFlag, string> = {
	stale:
		"stale: the Rust crate had no release in the 24 months before the snapshot date",
	"low-adoption":
		"low adoption: the Rust crate has under ~500k downloads in the last 90 days and under 100 GitHub stars",
};

export function crateFlagsTitle(flags: CrateFlag[]): string {
	return [
		...flags.map((f) => CRATE_FLAG_DESCRIPTIONS[f] ?? f),
		"This is about the crate's maintenance/adoption, not about the algorithm itself.",
	].join("\n");
}

/**
 * Tooltip lines (HTML) describing the implementation of `algorithm` on one
 * device: crate@version, HW features used, crate health flags.
 */
export function implTooltipHtml(
	meta: AlgorithmMeta | undefined,
	impl: PlatformAlgorithm | undefined,
): string {
	const lines: string[] = [];
	const crate = crateLabel(impl) ?? meta?.crate;
	if (crate) lines.push(`Crate: <code>${escapeHtml(crate)}</code>`);
	if (impl) {
		lines.push(
			`HW features used: ${
				impl.hw_features_used.length > 0
					? escapeHtml(impl.hw_features_used.join(", "))
					: "none"
			}`,
		);
	}
	if (meta && meta.crate_flags.length > 0) {
		lines.push(
			`<span style="color:#d97706">\u26A0 crate ${escapeHtml(
				meta.crate_flags.join(", "),
			)}</span> <i>(crate health, not the algorithm)</i>`,
		);
	}
	return lines.join("<br/>");
}
