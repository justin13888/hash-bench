import { LineChart } from "echarts/charts";
import {
	GridComponent,
	LegendComponent,
	TooltipComponent,
} from "echarts/components";
import * as echarts from "echarts/core";
import { CanvasRenderer } from "echarts/renderers";
import ReactEChartsCore from "echarts-for-react/lib/core";
import { useMemo } from "react";
import { valueAxisExtent } from "../lib/axis";
import { PLATFORM_COLORS } from "../lib/categories";
import { applyFilters } from "../lib/filter";
import { crateLabel, escapeHtml, formatBytes } from "../lib/format";
import type {
	AlgorithmMeta,
	BenchmarkResult,
	FilterState,
	PlatformInfo,
} from "../types";

echarts.use([
	LineChart,
	TooltipComponent,
	GridComponent,
	LegendComponent,
	CanvasRenderer,
]);

interface Props {
	benchmarks: BenchmarkResult[];
	algorithms: Record<string, AlgorithmMeta>;
	platforms: Map<string, PlatformInfo>;
	filters: FilterState;
}

/**
 * Throughput-vs-threads at the selected (device, size). The `threads`
 * filter is ignored — we sweep threads internally. Each line is one
 * algorithm. Lines for internally-parallel implementations are
 * drawn solid; single-stream lines are dashed so the user can see how the
 * parallel impl scales relative to the aggregate independent-stream baseline.
 */
export default function ThreadScalingChart({
	benchmarks,
	algorithms,
	platforms,
	filters,
}: Props) {
	const option = useMemo(() => {
		const platform = platforms.get(filters.platform);
		if (!platform) return null;

		// Sweep threads; keep device + size + algorithm-slice filters.
		const rows = applyFilters(benchmarks, algorithms, platforms, filters, {
			threads: false,
		});
		if (rows.length === 0) return null;

		const threadsSet = new Set<number>();
		const byAlgo = new Map<string, Map<number, BenchmarkResult>>();
		for (const r of rows) {
			threadsSet.add(r.threads);
			if (!byAlgo.has(r.algorithm)) byAlgo.set(r.algorithm, new Map());
			byAlgo.get(r.algorithm)?.set(r.threads, r);
		}
		const xs = [...threadsSet].sort((a, b) => a - b);

		const keys = [...byAlgo.keys()].sort((a, b) => {
			const aMax = Math.max(
				...[...(byAlgo.get(a)?.values() ?? [])].map((r) => r.throughput_bps),
			);
			const bMax = Math.max(
				...[...(byAlgo.get(b)?.values() ?? [])].map((r) => r.throughput_bps),
			);
			return bMax - aMax;
		});

		const series = keys.map((k, i) => {
			const meta = algorithms[k];
			const parallel = meta?.internally_parallel ?? false;
			return {
				name: k,
				type: "line" as const,
				symbol: "circle" as const,
				symbolSize: 6,
				lineStyle: {
					width: parallel ? 2.5 : 1.5,
					type: parallel ? ("solid" as const) : ("dashed" as const),
					color: PLATFORM_COLORS[i % PLATFORM_COLORS.length],
				},
				itemStyle: {
					color: PLATFORM_COLORS[i % PLATFORM_COLORS.length],
				},
				data: xs.map((t) => byAlgo.get(k)?.get(t)?.throughput_bps ?? null),
			};
		});

		const extent = valueAxisExtent(
			rows.map((r) => r.throughput_bps),
			filters.logScale,
		);

		return {
			tooltip: {
				trigger: "axis" as const,
				formatter: (
					params: Array<{
						seriesName: string;
						value: number;
						axisValue: string;
					}>,
				) => {
					const t = params[0]?.axisValue;
					const lines = params
						.filter((p) => p.value != null)
						.sort((a, b) => b.value - a.value)
						.map((p) => {
							const impl = platform.algorithms[p.seriesName];
							const crate = crateLabel(impl);
							const hw = impl?.hw_features_used.length
								? ` [${impl.hw_features_used.join(", ")}]`
								: "";
							const flags = algorithms[p.seriesName]?.crate_flags.length
								? " \u26A0"
								: "";
							return `${escapeHtml(p.seriesName)}${
								crate
									? ` <span style="opacity:.7">${escapeHtml(crate + hw)}${flags}</span>`
									: ""
							}: ${formatBytes(p.value)}`;
						})
						.join("<br/>");
					return `<b>${escapeHtml(platform.display_name)} · ${t} threads</b><br/>${lines}`;
				},
			},
			legend: {
				top: 0,
				type: "scroll" as const,
				textStyle: { fontSize: 10 },
			},
			grid: { left: 80, right: 40, top: 80, bottom: 50 },
			xAxis: {
				type: "category" as const,
				data: xs.map(String),
				name: "Threads",
				nameLocation: "middle" as const,
				nameGap: 30,
			},
			yAxis: {
				type: filters.logScale ? ("log" as const) : ("value" as const),
				...extent,
				name: "Throughput",
				nameLocation: "middle" as const,
				nameGap: 60,
				axisLabel: { formatter: (v: number) => formatBytes(v) },
			},
			series,
			animation: false,
		};
	}, [benchmarks, algorithms, platforms, filters]);

	if (!option) {
		return (
			<div className="mb-4 flex h-48 items-center justify-center rounded-lg border border-gray-200 bg-gray-50 dark:border-gray-800 dark:bg-gray-900">
				<p className="text-gray-400">
					No data for the selected device and size.
				</p>
			</div>
		);
	}

	return (
		<div className="mb-4 overflow-hidden rounded-lg border border-gray-200 bg-gray-50 dark:border-gray-800 dark:bg-gray-900">
			<ReactEChartsCore
				echarts={echarts}
				option={option}
				style={{ height: 500, width: "100%" }}
				notMerge
			/>
		</div>
	);
}
