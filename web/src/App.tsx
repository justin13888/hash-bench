import { useCallback, useEffect, useMemo, useState } from "react";
import BenchmarkChart from "./components/BenchmarkChart";
import CompareChart from "./components/CompareChart";
import Controls from "./components/Controls";
import DataTable from "./components/DataTable";
import ProvenancePanel from "./components/ProvenancePanel";
import ThreadScalingChart from "./components/ThreadScalingChart";
import WinnersHeatmap from "./components/WinnersHeatmap";
import WinnersSummary from "./components/WinnersSummary";
import { applyFilters } from "./lib/filter";
import type {
	BenchmarkResult,
	FilterState,
	PlatformInfo,
	ReportData,
} from "./types";

/**
 * Keep the thread-count and size selections valid for `platform`: retain the
 * current choice if that device measured it, otherwise fall back to its
 * smallest thread count / largest size.
 */
function snapToPlatform(
	filters: FilterState,
	platform: PlatformInfo,
): FilterState {
	const threads = platform.thread_counts.includes(filters.threadCount)
		? filters.threadCount
		: (platform.thread_counts[0] ?? 1);
	const size = platform.sizes.includes(filters.size)
		? filters.size
		: (platform.sizes[platform.sizes.length - 1] ?? "");
	return { ...filters, platform: platform.id, threadCount: threads, size };
}

/** Sizes measured by any of `platforms`, ordered by byte count. */
function sizesOf(platforms: PlatformInfo[], data: ReportData): string[] {
	const wanted = new Set(platforms.flatMap((p) => p.sizes));
	const order = new Map<string, number>();
	for (const b of data.benchmarks) order.set(b.size, b.size_bytes);
	return [...wanted].sort((a, b) => (order.get(a) ?? 0) - (order.get(b) ?? 0));
}

export default function App() {
	const [data, setData] = useState<ReportData | null>(null);
	const [error, setError] = useState<string | null>(null);
	const [filters, setFilters] = useState<FilterState | null>(null);

	useEffect(() => {
		fetch("/data/benchmarks.json")
			.then((r) => {
				if (!r.ok) throw new Error(`HTTP ${r.status}`);
				return r.json();
			})
			.then((d: ReportData) => {
				const first = d.platforms[0];
				if (!first) throw new Error("No devices in benchmark data");
				setData(d);
				setFilters(
					snapToPlatform(
						{
							platform: first.id,
							threadCount: first.thread_counts[0] ?? 1,
							size: "",
							category: "all",
							metric: "throughput",
							logScale: true,
							hwAcceleration: "all",
							outputBits: new Set(),
							outputKind: "all",
							internallyParallel: "all",
							keyedOnly: false,
							dosResistantOnly: false,
							ciTieGrouping: true,
							view: "bar",
							comparePlatforms: new Set(
								d.platforms.slice(0, 2).map((p) => p.id),
							),
							compareThreads: "single",
						},
						first,
					),
				);
			})
			.catch((e) => setError(e.message));
	}, []);

	const platforms = useMemo(
		() => new Map((data?.platforms ?? []).map((p) => [p.id, p])),
		[data],
	);

	const platform = filters ? platforms.get(filters.platform) : undefined;

	/** Rows for the selected device at the selected (threads, size). */
	const filtered = useMemo<BenchmarkResult[]>(() => {
		if (!data || !filters) return [];
		return applyFilters(data.benchmarks, data.algorithms, platforms, filters);
	}, [data, platforms, filters]);

	const availableOutputBits = useMemo(() => {
		if (!data) return [] as number[];
		return [
			...new Set(Object.values(data.algorithms).map((a) => a.output_bits)),
		].sort((a, b) => a - b);
	}, [data]);

	const updateFilter = useCallback(
		<K extends keyof FilterState>(key: K, value: FilterState[K]) => {
			setFilters((prev) => (prev ? { ...prev, [key]: value } : prev));
		},
		[],
	);

	const selectPlatform = useCallback(
		(id: string) => {
			const p = platforms.get(id);
			if (!p) return;
			setFilters((prev) => (prev ? snapToPlatform(prev, p) : prev));
		},
		[platforms],
	);

	const toggleComparePlatform = useCallback((id: string) => {
		setFilters((prev) => {
			if (!prev) return prev;
			const next = new Set(prev.comparePlatforms);
			if (next.has(id)) next.delete(id);
			else next.add(id);
			return { ...prev, comparePlatforms: next };
		});
	}, []);

	if (error) {
		return (
			<div className="flex min-h-screen items-center justify-center bg-gray-950 text-white">
				<div className="text-center">
					<h1 className="mb-2 text-2xl font-bold">hash-bench</h1>
					<p className="text-gray-400">
						No benchmark data available. Run benchmarks and redeploy.
					</p>
					<p className="mt-1 text-sm text-red-400">{error}</p>
				</div>
			</div>
		);
	}

	if (!data || !filters || !platform) {
		return (
			<div className="flex min-h-screen items-center justify-center bg-gray-950 text-white">
				<p className="text-gray-400">Loading benchmark data...</p>
			</div>
		);
	}

	const comparing = filters.view === "compare";
	const sizes = comparing
		? sizesOf(
				data.platforms.filter((p) => filters.comparePlatforms.has(p.id)),
				data,
			)
		: platform.sizes;

	return (
		<div className="min-h-screen bg-white text-gray-900 dark:bg-gray-950 dark:text-gray-100">
			<div className="mx-auto max-w-[1400px] p-4">
				<header className="mb-4">
					<h1 className="text-2xl font-bold">hash-bench</h1>
					<p className="text-sm text-gray-500 dark:text-gray-400">
						Interactive benchmark results for hashing algorithms in Rust
					</p>
				</header>

				<Controls
					platforms={data.platforms}
					filters={filters}
					threadCounts={platform.thread_counts}
					sizes={sizes}
					allOutputBits={availableOutputBits}
					onFilterChange={updateFilter}
					onPlatformSelect={selectPlatform}
					onComparePlatformToggle={toggleComparePlatform}
				/>

				{!comparing && <ProvenancePanel platform={platform} />}

				{filters.view === "bar" && (
					<BenchmarkChart
						benchmarks={filtered}
						algorithms={data.algorithms}
						platform={platform}
						filters={filters}
					/>
				)}
				{filters.view === "heatmap" && (
					<WinnersHeatmap
						benchmarks={data.benchmarks}
						algorithms={data.algorithms}
						platforms={platforms}
						filters={filters}
					/>
				)}
				{filters.view === "threads-line" && (
					<ThreadScalingChart
						benchmarks={data.benchmarks}
						algorithms={data.algorithms}
						platforms={platforms}
						filters={filters}
					/>
				)}
				{filters.view === "winners-summary" && (
					<WinnersSummary
						benchmarks={data.benchmarks}
						algorithms={data.algorithms}
						platforms={platforms}
						filters={filters}
					/>
				)}
				{comparing && (
					<CompareChart
						benchmarks={data.benchmarks}
						algorithms={data.algorithms}
						platforms={platforms}
						filters={filters}
					/>
				)}

				{!comparing && (
					<DataTable
						benchmarks={filtered}
						algorithms={data.algorithms}
						platform={platform}
						filters={filters}
					/>
				)}

				<footer className="mt-8 border-t border-gray-200 pt-4 text-center text-xs text-gray-400 dark:border-gray-800 dark:text-gray-500">
					<p>
						Generated: {new Date(data.generated_at_unix_ms).toLocaleString()}
					</p>
					<a
						href="https://github.com/justin13888/hash-bench"
						target="_blank"
						rel="noopener noreferrer"
						className="text-blue-500 hover:underline"
					>
						github.com/justin13888/hash-bench
					</a>
				</footer>
			</div>
		</div>
	);
}
