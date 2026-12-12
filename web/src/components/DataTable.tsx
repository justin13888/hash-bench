import { useCallback, useMemo, useState } from "react";
import { formatBytes, formatNs } from "../lib/format";
import { adjacencyTierRanks, ciSpread, isNoisy } from "../lib/stats";
import type {
	AlgorithmMeta,
	BenchmarkResult,
	FilterState,
	Metric,
	PlatformAlgorithm,
	PlatformInfo,
} from "../types";
import { CrateCell, HwBadges } from "./ImplInfo";

interface Props {
	/** Rows already filtered to one device, one thread count and one size. */
	benchmarks: BenchmarkResult[];
	algorithms: Record<string, AlgorithmMeta>;
	platform: PlatformInfo;
	filters: FilterState;
}

type SortKey =
	| "algorithm"
	| "category"
	| "crate"
	| "throughput_bps"
	| "mean_ns"
	| "median_ns";

interface Row extends BenchmarkResult {
	meta: AlgorithmMeta | undefined;
	impl: PlatformAlgorithm | undefined;
	category: string;
	crate: string;
}

export default function DataTable({
	benchmarks,
	algorithms,
	platform,
	filters,
}: Props) {
	const [sortKey, setSortKey] = useState<SortKey>("throughput_bps");
	const [sortAsc, setSortAsc] = useState(false);

	const handleSort = useCallback(
		(key: SortKey) => {
			if (sortKey === key) {
				setSortAsc((prev) => !prev);
			} else {
				setSortKey(key);
				setSortAsc(
					key === "algorithm" ||
						key === "crate" ||
						key === "mean_ns" ||
						key === "median_ns",
				);
			}
		},
		[sortKey],
	);

	const sorted = useMemo<Row[]>(() => {
		const rows: Row[] = benchmarks.map((b) => {
			const meta = algorithms[b.algorithm];
			const impl = platform.algorithms[b.algorithm];
			return {
				...b,
				meta,
				impl,
				category: meta?.category ?? "unknown",
				crate: impl?.crate ?? meta?.crate ?? "",
			};
		});

		rows.sort((a, b) => {
			let va: string | number;
			let vb: string | number;

			switch (sortKey) {
				case "algorithm":
					va = a.algorithm.toLowerCase();
					vb = b.algorithm.toLowerCase();
					break;
				case "category":
					va = a.category;
					vb = b.category;
					break;
				case "crate":
					va = a.crate;
					vb = b.crate;
					break;
				case "throughput_bps":
					va = a.throughput_bps;
					vb = b.throughput_bps;
					break;
				case "mean_ns":
					va = a.mean_ns;
					vb = b.mean_ns;
					break;
				case "median_ns":
					va = a.median_ns;
					vb = b.median_ns;
					break;
			}

			if (va < vb) return sortAsc ? -1 : 1;
			if (va > vb) return sortAsc ? 1 : -1;
			return 0;
		});

		return rows;
	}, [benchmarks, algorithms, platform, sortKey, sortAsc]);

	const tierRanks = useMemo(() => {
		if (!filters.ciTieGrouping) return null;
		// Tier ranks only make sense when sorting by a performance metric in the
		// "best first" direction. Throughput is best when largest; latency when
		// smallest. Other sort keys don't carry a statistical ordering, so skip
		// tier rendering for them.
		const metric: Metric | null =
			sortKey === "throughput_bps" && !sortAsc
				? "throughput"
				: (sortKey === "mean_ns" || sortKey === "median_ns") && sortAsc
					? "latency"
					: null;
		if (metric === null) return null;
		return adjacencyTierRanks(sorted, metric);
	}, [sorted, filters.ciTieGrouping, sortKey, sortAsc]);

	const arrow = (key: SortKey) =>
		sortKey === key ? (sortAsc ? " ▲" : " ▼") : "";

	if (benchmarks.length === 0) return null;

	return (
		<div className="overflow-x-auto rounded-lg border border-gray-200 bg-gray-50 dark:border-gray-800 dark:bg-gray-900">
			<p className="px-3 pt-3 text-xs text-gray-500 dark:text-gray-400">
				{platform.display_name} · {filters.threadCount} thread
				{filters.threadCount === 1 ? "" : "s"} · {filters.size}
			</p>
			<table className="w-full text-sm">
				<thead>
					<tr>
						{tierRanks && (
							<Th numeric>
								<abbr title="Tier rank — rows whose 95% CIs overlap share a tier.">
									Tier
								</abbr>
							</Th>
						)}
						<Th onClick={() => handleSort("algorithm")}>
							Algorithm{arrow("algorithm")}
						</Th>
						<Th onClick={() => handleSort("crate")}>
							<abbr title="Rust crate and version benchmarked on this device">
								Crate
							</abbr>
							{arrow("crate")}
						</Th>
						<Th onClick={() => handleSort("category")}>
							Category{arrow("category")}
						</Th>
						<Th numeric>Bits</Th>
						<Th>
							<abbr title="Dedicated ISA features the implementation used on this device">
								HW used
							</abbr>
						</Th>
						<Th>Keyed</Th>
						<Th>DoS-res.</Th>
						<Th onClick={() => handleSort("throughput_bps")} numeric>
							Throughput{arrow("throughput_bps")}
						</Th>
						<Th onClick={() => handleSort("mean_ns")} numeric>
							Mean Latency{arrow("mean_ns")}
						</Th>
						<Th onClick={() => handleSort("median_ns")} numeric>
							Median Latency{arrow("median_ns")}
						</Th>
						<Th numeric>95% CI</Th>
					</tr>
				</thead>
				<tbody>
					{sorted.map((b, i) => (
						<tr
							key={b.algorithm}
							className="border-t border-gray-200 dark:border-gray-800"
						>
							{tierRanks && (
								<td className="px-3 py-2 text-right tabular-nums">
									#{tierRanks[i]}
									{i > 0 && tierRanks[i] === tierRanks[i - 1] ? "=" : ""}
								</td>
							)}
							<td className="px-3 py-2" title={b.meta?.notes}>
								{b.algorithm}
							</td>
							<td className="px-3 py-2">
								<CrateCell meta={b.meta} impl={b.impl} />
							</td>
							<td className="px-3 py-2">
								<span
									className={`inline-block rounded px-1.5 py-0.5 text-xs font-semibold ${
										b.category === "cryptographic"
											? "bg-blue-100 text-blue-700 dark:bg-blue-900/30 dark:text-blue-400"
											: "bg-teal-100 text-teal-700 dark:bg-teal-900/30 dark:text-teal-400"
									}`}
								>
									{b.category}
								</span>
							</td>
							<td className="px-3 py-2 text-right tabular-nums">
								{b.meta?.output_bits ?? "—"}
							</td>
							<td className="px-3 py-2">
								<HwBadges features={b.impl?.hw_features_used ?? []} />
							</td>
							<td className="px-3 py-2">{b.meta?.keyed ? "✓" : ""}</td>
							<td className="px-3 py-2">{b.meta?.dos_resistant ? "✓" : ""}</td>
							<td className="px-3 py-2 text-right tabular-nums">
								{formatBytes(b.throughput_bps)}
							</td>
							<td className="px-3 py-2 text-right tabular-nums">
								{formatNs(b.mean_ns)}
							</td>
							<td className="px-3 py-2 text-right tabular-nums">
								{formatNs(b.median_ns)}
							</td>
							<td className="px-3 py-2 text-right tabular-nums">
								{formatNs(b.ci_lower_ns)} – {formatNs(b.ci_upper_ns)}
								{isNoisy(b) && (
									<span
										className="ml-1 text-amber-600"
										title={`Noisy: the 95% CI spans ${(ciSpread(b) * 100).toFixed(0)}% of the median`}
									>
										⚠
									</span>
								)}
							</td>
						</tr>
					))}
				</tbody>
			</table>
		</div>
	);
}

function Th({
	children,
	onClick,
	numeric,
}: {
	children: React.ReactNode;
	onClick?: () => void;
	numeric?: boolean;
}) {
	return (
		<th
			onClick={onClick}
			className={`sticky top-0 bg-gray-50 px-3 py-2 font-semibold whitespace-nowrap dark:bg-gray-900 ${
				onClick ? "cursor-pointer select-none hover:text-blue-500" : ""
			} ${numeric ? "text-right" : "text-left"}`}
		>
			{children}
		</th>
	);
}
