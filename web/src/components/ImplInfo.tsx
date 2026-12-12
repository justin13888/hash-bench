import { crateFlagsTitle, crateLabel } from "../lib/format";
import type { AlgorithmMeta, PlatformAlgorithm } from "../types";

/** Small warning marker for crate health flags (stale / low-adoption). */
export function CrateFlagMarker({ meta }: { meta: AlgorithmMeta | undefined }) {
	if (!meta || meta.crate_flags.length === 0) return null;
	return (
		<abbr
			title={crateFlagsTitle(meta.crate_flags)}
			className="ml-1 cursor-help rounded bg-amber-100 px-1 text-[10px] font-semibold text-amber-800 no-underline dark:bg-amber-900/30 dark:text-amber-400"
		>
			⚠ {meta.crate_flags.join(", ")}
		</abbr>
	);
}

/** `crate@version` as measured on the selected device, plus health flags. */
export function CrateCell({
	meta,
	impl,
}: {
	meta: AlgorithmMeta | undefined;
	impl: PlatformAlgorithm | undefined;
}) {
	const label = crateLabel(impl) ?? meta?.crate;
	return (
		<span className="whitespace-nowrap">
			{label ? (
				<code className="text-xs">{label}</code>
			) : (
				<span className="text-gray-400">—</span>
			)}
			<CrateFlagMarker meta={meta} />
		</span>
	);
}

/** Dedicated ISA features the implementation used on the selected device. */
export function HwBadges({ features }: { features: string[] }) {
	if (features.length === 0) return <span className="text-gray-400">—</span>;
	return (
		<div className="flex flex-wrap gap-1">
			{features.map((f) => (
				<code
					key={f}
					className="rounded bg-violet-100 px-1.5 py-0.5 text-xs text-violet-800 dark:bg-violet-900/30 dark:text-violet-300"
				>
					{f}
				</code>
			))}
		</div>
	);
}
