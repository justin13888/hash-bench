import { BarChart } from "echarts/charts";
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
import {
	crateLabel,
	escapeHtml,
	formatDateTime,
	formatValue,
} from "../lib/format";
import { metricValue } from "../lib/stats";
import type {
	AlgorithmMeta,
	BenchmarkResult,
	FilterState,
	PlatformInfo,
} from "../types";

echarts.use([
	BarChart,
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

interface Device {
	info: PlatformInfo;
	threads: number;
	label: string;
	rows: Map<string, BenchmarkResult>;
	/** Algorithms measured at this coordinate before algorithm-slice filters. */
	measured: Set<string>;
}

/** Thread count used for a device under the selected compare mode. */
function deviceThreads(p: PlatformInfo, mode: FilterState["compareThreads"]) {
	if (p.thread_counts.length === 0) return 1;
	if (mode === "max") return Math.max(...p.thread_counts);
	return p.thread_counts.includes(1) ? 1 : Math.min(...p.thread_counts);
}

/**
 * Explicit cross-device comparison: grouped horizontal bars, one bar per
 * selected device for each algorithm, at the selected size and either 1
 * thread or each device's max thread count. Algorithm-slice filters apply.
 * An algorithm a device did not measure (e.g. skipped for lack of a CPU
 * feature) is drawn as a labelled "missing" stub, never as 0.
 */
export default function CompareChart({
	benchmarks,
	algorithms,
	platforms,
	filters,
}: Props) {
	const devices = useMemo<Device[]>(() => {
		const selected = [...platforms.values()].filter((p) =>
			filters.comparePlatforms.has(p.id),
		);
		const rows = applyFilters(benchmarks, algorithms, platforms, filters, {
			platform: false,
			threads: false,
		});
		return selected.map((info) => {
			const threads = deviceThreads(info, filters.compareThreads);
			const byAlgo = new Map<string, BenchmarkResult>();
			for (const r of rows) {
				if (r.platform === info.id && r.threads === threads) {
					byAlgo.set(r.algorithm, r);
				}
			}
			const measured = new Set(
				benchmarks
					.filter(
						(b) =>
							b.platform === info.id &&
							b.threads === threads &&
							b.size === filters.size,
					)
					.map((b) => b.algorithm),
			);
			return {
				info,
				threads,
				label: `${info.display_name} (${threads} thread${threads === 1 ? "" : "s"})`,
				rows: byAlgo,
				measured,
			};
		});
	}, [benchmarks, algorithms, platforms, filters]);

	const algos = useMemo(() => {
		const set = new Set<string>();
		for (const d of devices) for (const a of d.rows.keys()) set.add(a);
		// Best (by mean across devices that have it) at the top of the chart:
		// ECharts category axes render bottom-up.
		const score = (a: string) => {
			const vals = devices
				.map((d) => d.rows.get(a))
				.filter((r): r is BenchmarkResult => !!r)
				.map((r) => metricValue(r, filters.metric));
			return vals.reduce((s, v) => s + v, 0) / Math.max(vals.length, 1);
		};
		const sign = filters.metric === "throughput" ? 1 : -1;
		return [...set].sort((a, b) => sign * (score(a) - score(b)));
	}, [devices, filters.metric]);

	const missing = useMemo(() => {
		const out: Array<{ device: string; algorithm: string; reason: string }> =
			[];
		for (const d of devices) {
			for (const a of algos) {
				if (d.rows.has(a)) continue;
				out.push({
					device: d.info.display_name,
					algorithm: a,
					reason: missingReason(d, a),
				});
			}
		}
		return out;
	}, [devices, algos]);

	const option = useMemo(() => {
		if (devices.length < 2 || algos.length === 0) return null;
		const { metric } = filters;

		const all: number[] = [];
		for (const d of devices) {
			for (const r of d.rows.values()) {
				// No whiskers are drawn here, so fit the bars only.
				all.push(metricValue(r, metric));
			}
		}
		const extent = valueAxisExtent(all, filters.logScale);
		const showLabels = devices.length <= 3;

		const series = devices.map((d, di) => ({
			name: d.label,
			type: "bar" as const,
			barMaxWidth: 16,
			itemStyle: { color: PLATFORM_COLORS[di % PLATFORM_COLORS.length] },
			data: algos.map((a) => {
				const r = d.rows.get(a);
				if (r) return { value: metricValue(r, metric) };
				// Zero-length stub at the axis origin with an explicit label so a
				// missing measurement is never mistaken for a slow one.
				return {
					value: extent.min,
					itemStyle: { color: "transparent" },
					label: {
						show: true,
						position: "right" as const,
						fontSize: 9,
						color: "#9ca3af",
						formatter: "missing",
					},
				};
			}),
			label: {
				show: showLabels,
				position: "right" as const,
				fontSize: 9,
				formatter: (p: { value: number }) => formatValue(p.value, metric),
			},
		}));

		return {
			tooltip: {
				trigger: "axis" as const,
				axisPointer: { type: "shadow" as const },
				formatter(params: Array<{ dataIndex: number }>) {
					const algo = algos[params[0].dataIndex];
					const meta = algorithms[algo];
					const lines = [
						`<b>${escapeHtml(algo)}</b> (${meta?.category ?? "unknown"})`,
					];
					if (meta && meta.crate_flags.length > 0) {
						lines.push(
							`<span style="color:#d97706">⚠ crate ${escapeHtml(meta.crate_flags.join(", "))}</span> <i>(crate health, not the algorithm)</i>`,
						);
					}
					devices.forEach((d, di) => {
						const color = PLATFORM_COLORS[di % PLATFORM_COLORS.length];
						const dot = `<span style="display:inline-block;width:8px;height:8px;border-radius:4px;background:${color};margin-right:4px"></span>`;
						const r = d.rows.get(algo);
						const impl = d.info.algorithms[algo];
						const crate = crateLabel(impl);
						const hw =
							impl && impl.hw_features_used.length > 0
								? ` · HW: ${escapeHtml(impl.hw_features_used.join(", "))}`
								: "";
						const value = r
							? `<b>${formatValue(metricValue(r, metric), metric)}</b>`
							: `<i>missing</i> (${escapeHtml(missingReason(d, algo))})`;
						lines.push(
							`${dot}${escapeHtml(d.label)}: ${value}` +
								(crate
									? `<br/><span style="opacity:.7;margin-left:12px">${escapeHtml(crate)}${hw}</span>`
									: ""),
						);
					});
					return lines.join("<br/>");
				},
			},
			legend: { top: 0, type: "scroll" as const },
			grid: { left: 160, right: 90, top: 40, bottom: 40 },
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
				data: algos,
				axisLabel: { fontSize: 11 },
				axisTick: { show: false },
			},
			series,
			animation: true,
			animationDuration: 300,
		};
	}, [devices, algos, algorithms, filters]);

	if (filters.comparePlatforms.size < 2) {
		return (
			<div className="mb-4 flex h-48 items-center justify-center rounded-lg border border-gray-200 bg-gray-50 dark:border-gray-800 dark:bg-gray-900">
				<p className="text-gray-400">Select at least two devices to compare.</p>
			</div>
		);
	}

	if (!option) {
		return (
			<div className="mb-4 flex h-48 items-center justify-center rounded-lg border border-gray-200 bg-gray-50 dark:border-gray-800 dark:bg-gray-900">
				<p className="text-gray-400">No data for current filter combination.</p>
			</div>
		);
	}

	const height = Math.max(
		400,
		algos.length * Math.max(28, devices.length * 14) + 100,
	);

	return (
		<div className="mb-4 overflow-hidden rounded-lg border border-gray-200 bg-gray-50 dark:border-gray-800 dark:bg-gray-900">
			<ReactEChartsCore
				echarts={echarts}
				option={option}
				style={{ height, width: "100%" }}
				notMerge
			/>
			<div className="border-t border-gray-200 p-4 text-xs text-gray-500 dark:border-gray-800 dark:text-gray-400">
				<p className="mb-1">
					Size {filters.size}; each device at{" "}
					{filters.compareThreads === "single"
						? "1 thread"
						: "its maximum benchmarked thread count"}
					. Implementations (crate versions, HW features) can differ per device
					— hover a row for details.
				</p>
				<ul className="mb-1 list-inside list-disc">
					{devices.map((d) => (
						<li key={d.info.id}>
							<span className="font-medium text-gray-700 dark:text-gray-300">
								{d.info.display_name}
							</span>
							: {d.threads} thread{d.threads === 1 ? "" : "s"}, run{" "}
							{formatDateTime(d.info.started_at_unix_ms)}, commit{" "}
							<code>{d.info.build.git_commit.slice(0, 7)}</code>
						</li>
					))}
				</ul>
				{missing.length > 0 && (
					<p>
						Missing:{" "}
						{missing
							.map((m) => `${m.algorithm} on ${m.device} (${m.reason})`)
							.join("; ")}
					</p>
				)}
			</div>
		</div>
	);
}

function missingReason(d: Device, algorithm: string): string {
	if (d.measured.has(algorithm)) return "excluded by filters on this device";
	const skipped = d.info.skipped.find((s) => s.algorithm === algorithm);
	return skipped ? `skipped: ${skipped.reason}` : "not measured";
}
