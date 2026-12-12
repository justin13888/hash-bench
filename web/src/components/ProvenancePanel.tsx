import { formatDateTime } from "../lib/format";
import type { PlatformInfo } from "../types";

const REPO_URL = "https://github.com/justin13888/hash-bench";

/** Where, when and how the selected device's results were produced. */
export default function ProvenancePanel({
	platform,
}: {
	platform: PlatformInfo;
}) {
	const { build } = platform;
	const commitKnown = /^[0-9a-f]{40}$/.test(build.git_commit);
	const durationS = Math.max(
		0,
		(platform.finished_at_unix_ms - platform.started_at_unix_ms) / 1000,
	);

	const commit = commitKnown ? (
		<>
			<a
				href={`${REPO_URL}/commit/${build.git_commit}`}
				target="_blank"
				rel="noopener noreferrer"
				className="font-mono text-blue-500 hover:underline"
				title={build.git_commit}
			>
				{build.git_commit.slice(0, 7)}
			</a>
			{build.git_dirty && (
				<span
					className="ml-1 text-amber-600 dark:text-amber-400"
					title="Built from a working tree with uncommitted changes"
				>
					(dirty)
				</span>
			)}
		</>
	) : (
		<span className="font-mono">{build.git_commit}</span>
	);

	const items: Array<[string, React.ReactNode]> = [
		["Device", platform.device_model ?? "—"],
		["CPU", platform.cpu_model ?? "—"],
		[
			"OS",
			platform.os_version
				? `${platform.os} (${platform.os_version})`
				: platform.os,
		],
		["Arch", platform.arch],
		[
			"Cores",
			`${platform.physical_cores} physical / ${platform.logical_cores} logical`,
		],
		[
			"Run",
			`${formatDateTime(platform.started_at_unix_ms)} → ${formatDateTime(
				platform.finished_at_unix_ms,
			)} (${durationS.toFixed(0)} s)`,
		],
		["Commit", commit],
		["rustc", <code key="rustc">{build.rustc}</code>],
		[
			"Target",
			<code key="target">
				{build.target} ({build.profile})
			</code>,
		],
		[
			"RUSTFLAGS",
			build.rustflags.trim() ? (
				<code key="flags">{build.rustflags}</code>
			) : (
				"none"
			),
		],
		["Methodology", `v${platform.methodology_version}`],
	];

	return (
		<details className="mb-4 rounded-lg border border-gray-200 bg-gray-50 p-4 text-sm dark:border-gray-800 dark:bg-gray-900">
			<summary className="cursor-pointer text-xs font-semibold tracking-wide text-gray-500 uppercase hover:text-blue-500 dark:text-gray-400">
				Provenance — {platform.display_name}
				<span className="ml-2 font-normal normal-case">
					run {formatDateTime(platform.started_at_unix_ms)} · commit{" "}
					{build.git_commit.slice(0, 7)}
					{build.git_dirty ? " (dirty)" : ""} · methodology v
					{platform.methodology_version}
					{platform.skipped.length > 0
						? ` · ${platform.skipped.length} skipped`
						: ""}
				</span>
			</summary>
			<dl className="mt-3 grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1">
				{items.map(([k, v]) => (
					<div key={k} className="contents">
						<dt className="text-gray-500 dark:text-gray-400">{k}</dt>
						<dd className="break-all">{v}</dd>
					</div>
				))}
				<dt className="text-gray-500 dark:text-gray-400">Skipped</dt>
				<dd>
					{platform.skipped.length === 0 ? (
						"none"
					) : (
						<ul className="list-inside list-disc">
							{platform.skipped.map((s) => (
								<li key={s.algorithm}>
									<span className="font-medium">{s.algorithm}</span>: {s.reason}
								</li>
							))}
						</ul>
					)}
				</dd>
			</dl>
		</details>
	);
}
