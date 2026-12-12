import { BarChart, CustomChart } from "echarts/charts";
import { GridComponent, TooltipComponent } from "echarts/components";
import * as echarts from "echarts/core";
import { CanvasRenderer } from "echarts/renderers";
import ReactEChartsCore from "echarts-for-react/lib/core";
import { useMemo } from "react";
import { valueAxisExtent } from "../lib/axis";
import { CRYPTO_COLOR, NONCRYPTO_COLOR } from "../lib/categories";
import {
	escapeHtml,
	formatBytes,
	formatNs,
	formatValue,
	implTooltipHtml,
} from "../lib/format";
import {
	axisCiBounds,
	ciBounds,
	ciSpread,
	isNoisy,
	metricValue,
} from "../lib/stats";
import type {
	AlgorithmMeta,
	BenchmarkResult,
	FilterState,
	PlatformInfo,
} from "../types";

echarts.use([
	BarChart,
	CustomChart,
	TooltipComponent,
	GridComponent,
	CanvasRenderer,
]);

interface Props {
	/** Rows already filtered to one device, one thread count and one size. */
	benchmarks: BenchmarkResult[];
	algorithms: Record<string, AlgorithmMeta>;
	platform: PlatformInfo;
	filters: FilterState;
}

export default function BenchmarkChart({
	benchmarks,
	algorithms,
	platform,
	filters,
}: Props) {
	const option = useMemo(() => {
		if (benchmarks.length === 0) return null;
		return buildOption(benchmarks, algorithms, platform, filters);
	}, [benchmarks, algorithms, platform, filters]);

	const chartHeight = useMemo(() => {
		const n = new Set(benchmarks.map((b) => b.algorithm)).size;
		const barH = Math.max(24, Math.min(36, 600 / Math.max(n, 1)));
		return Math.max(400, n * barH + 100);
	}, [benchmarks]);

	if (!option) {
		return (
			<div className="mb-4 flex h-48 items-center justify-center rounded-lg border border-gray-200 bg-gray-50 dark:border-gray-800 dark:bg-gray-900">
				<p className="text-gray-400">No data for current filter combination.</p>
			</div>
		);
	}

	return (
		<div className="mb-4 overflow-hidden rounded-lg border border-gray-200 bg-gray-50 dark:border-gray-800 dark:bg-gray-900">
			<ReactEChartsCore
				echarts={echarts}
				option={option}
				style={{ height: chartHeight, width: "100%" }}
				notMerge
			/>
		</div>
	);
}

function buildOption(
	benchmarks: BenchmarkResult[],
	algorithms: Record<string, AlgorithmMeta>,
	platform: PlatformInfo,
	filters: FilterState,
) {
	const { metric } = filters;
	// Inputs are single-device, single-coordinate: one row per algorithm.
	const entries = [...benchmarks];
	if (metric === "throughput") {
		entries.sort((a, b) => a.throughput_bps - b.throughput_bps);
	} else {
		entries.sort((a, b) => b.mean_ns - a.mean_ns);
	}

	const labels = entries.map((e) => e.algorithm);
	const values = entries.map((e) => metricValue(e, metric));
	const errorData = entries.map((e) => ciBounds(e, metric));
	const colors = entries.map((e) =>
		algorithms[e.algorithm]?.category === "cryptographic"
			? CRYPTO_COLOR
			: NONCRYPTO_COLOR,
	);

	// Fit the axis to the visible bars and their CI whiskers (whiskers capped,
	// so a single very noisy cell cannot squash the chart; see axisCiBounds).
	const extent = valueAxisExtent(
		[...values, ...entries.flatMap((e) => axisCiBounds(e, metric))],
		filters.logScale,
	);

	return {
		tooltip: {
			trigger: "axis" as const,
			axisPointer: { type: "shadow" as const },
			formatter(params: Array<{ dataIndex: number }>) {
				const b = entries[params[0].dataIndex];
				const meta = algorithms[b.algorithm];
				const impl = platform.algorithms[b.algorithm];
				const [lo, hi] = errorData[params[0].dataIndex];
				return [
					`<b>${escapeHtml(b.algorithm)}</b> <span style="opacity:.7">on ${escapeHtml(platform.display_name)}</span>`,
					`Category: ${meta?.category ?? "unknown"}`,
					implTooltipHtml(meta, impl),
					`Throughput: ${formatBytes(b.throughput_bps)}`,
					`Mean latency: ${formatNs(b.mean_ns)}`,
					`Median latency: ${formatNs(b.median_ns)}`,
					`95% CI: ${formatValue(lo, metric)} – ${formatValue(hi, metric)}`,
					isNoisy(b)
						? `<span style="color:#d97706">⚠ Noisy: the CI spans ${(ciSpread(b) * 100).toFixed(0)}% of the median</span>`
						: "",
				]
					.filter(Boolean)
					.join("<br/>");
			},
		},
		grid: { left: 160, right: 90, top: 20, bottom: 40 },
		xAxis: {
			type: filters.logScale ? ("log" as const) : ("value" as const),
			min: extent.min,
			max: extent.max,
			name: metric === "throughput" ? "Throughput" : "Latency",
			nameLocation: "middle" as const,
			nameGap: 25,
			axisLabel: {
				formatter: (val: number) => formatValue(val, metric),
			},
		},
		yAxis: {
			type: "category" as const,
			data: labels,
			axisLabel: { fontSize: 11 },
			axisTick: { show: false },
		},
		series: [
			{
				type: "bar" as const,
				data: values.map((v, i) => ({
					value: v,
					itemStyle: { color: colors[i] },
				})),
				barMaxWidth: 30,
				label: {
					show: true,
					position: "right" as const,
					fontSize: 10,
					formatter: (p: { value: number }) => formatValue(p.value, metric),
				},
			},
			{
				// 95% CI whiskers. Data carries [value, categoryIndex, lo, hi] so
				// that x-extent bookkeeping also sees the whisker ends.
				type: "custom" as const,
				encode: { x: [0, 2, 3], y: 1 },
				renderItem(
					_params: unknown,
					api: {
						value: (dim: number) => number;
						coord: (val: [number, number]) => [number, number];
					},
				) {
					const catIdx = api.value(1);
					const loPoint = api.coord([api.value(2), catIdx]);
					const hiPoint = api.coord([api.value(3), catIdx]);
					const halfH = 4;
					const style = { stroke: "#888", lineWidth: 1 };
					return {
						type: "group",
						children: [
							{
								type: "line",
								shape: {
									x1: loPoint[0],
									y1: loPoint[1],
									x2: hiPoint[0],
									y2: hiPoint[1],
								},
								style,
							},
							{
								type: "line",
								shape: {
									x1: loPoint[0],
									y1: loPoint[1] - halfH,
									x2: loPoint[0],
									y2: loPoint[1] + halfH,
								},
								style,
							},
							{
								type: "line",
								shape: {
									x1: hiPoint[0],
									y1: hiPoint[1] - halfH,
									x2: hiPoint[0],
									y2: hiPoint[1] + halfH,
								},
								style,
							},
						],
					};
				},
				data: values.map((v, i) => [v, i, errorData[i][0], errorData[i][1]]),
				clip: true,
				silent: true,
				z: 10,
			},
		],
		animation: true,
		animationDuration: 300,
	};
}
