export interface BenchmarkResult {
	platform: string;
	threads: number;
	/** Algorithm name — the unique implementation identity (one per algorithm). */
	algorithm: string;
	size: string;
	size_bytes: number;
	/**
	 * Bytes hashed per measured unit: `size × threads` for single-stream
	 * algorithms, `size` for internally-parallel ones. Throughput (and its CI)
	 * is `bytes_per_unit / latency`.
	 */
	bytes_per_unit: number;
	mean_ns: number;
	median_ns: number;
	stddev_ns: number;
	ci_lower_ns: number;
	ci_upper_ns: number;
	throughput_bps: number;
}

export interface BuildInfo {
	git_commit: string;
	git_dirty: boolean;
	rustc: string;
	target: string;
	profile: string;
	rustflags: string;
	target_features: string[];
}

/** How an algorithm was implemented on one particular device. */
export interface PlatformAlgorithm {
	crate: string;
	crate_version: string;
	/** Dedicated ISA features the implementation actually used on this device. */
	hw_features_used: string[];
}

export interface SkippedAlgorithm {
	algorithm: string;
	reason: string;
}

export interface PlatformInfo {
	id: string;
	display_name: string;
	cpu_model: string | null;
	device_model: string | null;
	os: string;
	os_version: string | null;
	arch: string;
	physical_cores: number;
	logical_cores: number;
	thread_counts: number[];
	sizes: string[];
	build: BuildInfo;
	methodology_version: number;
	started_at_unix_ms: number;
	finished_at_unix_ms: number;
	/** Keyed by algorithm name. */
	algorithms: Record<string, PlatformAlgorithm>;
	skipped: SkippedAlgorithm[];
}

export type CrateFlag = "stale" | "low-adoption";

export interface AlgorithmMeta {
	name: string;
	crate: string;
	output_bits: number;
	output_kind: "fixed" | "xof";
	category: "cryptographic" | "non-cryptographic";
	internally_parallel: boolean;
	keyed: boolean;
	dos_resistant: boolean;
	may_use_hw_features: string[];
	requires: string | null;
	crate_flags: CrateFlag[];
	notes: string;
}

export interface ReportData {
	generated_at_unix_ms: number;
	platforms: PlatformInfo[];
	benchmarks: BenchmarkResult[];
	/** Keyed by algorithm name. */
	algorithms: Record<string, AlgorithmMeta>;
}

export type Metric = "throughput" | "latency";
export type CategoryFilter = "all" | "cryptographic" | "non-cryptographic";
/** Driven by `hw_features_used` on the device each row was measured on. */
export type HwAccelFilter = "all" | "hw-used" | "no-hw";
export type OutputKindFilter = "all" | "fixed" | "xof";
export type TernaryFilter = "all" | "yes" | "no";
/** `"single"` = 1 thread everywhere; `"max"` = each device's max thread count. */
export type CompareThreadsMode = "single" | "max";
export type ViewKind =
	| "bar"
	| "heatmap"
	| "threads-line"
	| "winners-summary"
	| "compare";

export interface FilterState {
	/** The one device shown by every single-device view. */
	platform: string;
	threadCount: number;
	size: string;
	category: CategoryFilter;
	metric: Metric;
	logScale: boolean;

	hwAcceleration: HwAccelFilter;
	/** Empty set = all output widths permitted. */
	outputBits: Set<number>;
	outputKind: OutputKindFilter;
	internallyParallel: TernaryFilter;
	keyedOnly: boolean;
	dosResistantOnly: boolean;

	/** When true, the data table groups rows whose 95% CIs overlap into tiers. */
	ciTieGrouping: boolean;
	view: ViewKind;

	/** Devices shown side by side in the "compare" view (≥2 to render). */
	comparePlatforms: Set<string>;
	compareThreads: CompareThreadsMode;
}
