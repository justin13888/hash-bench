/**
 * Explicit value-axis extent that fits every plotted value *and* every CI
 * whisker end. ECharts derives auto extents from series data only, so error
 * bars drawn by a custom series fall outside the axis; computing min/max
 * ourselves makes the axis track exactly what is visible for the current
 * filter combination.
 *
 * - Linear: `[0, niceCeil(max)]` — bars always grow from zero.
 * - Log: whole decades around the positive values, so `min > 0` always.
 */
export function valueAxisExtent(
	values: number[],
	log: boolean,
): { min: number; max: number } {
	const finite = values.filter((v) => Number.isFinite(v));
	if (log) {
		const positive = finite.filter((v) => v > 0);
		if (positive.length === 0) return { min: 1, max: 10 };
		const lo = Math.min(...positive);
		const hi = Math.max(...positive);
		const min = 10 ** Math.floor(Math.log10(lo));
		let max = 10 ** Math.ceil(Math.log10(hi));
		if (max <= min) max = min * 10;
		return { min, max };
	}
	const hi = Math.max(0, ...finite);
	return { min: 0, max: hi > 0 ? niceCeil(hi * 1.05) : 1 };
}

/** Round up to 1, 2, 2.5, 5 or 10 × a power of ten. */
function niceCeil(x: number): number {
	const pow = 10 ** Math.floor(Math.log10(x));
	for (const step of [1, 2, 2.5, 5, 10]) {
		if (step * pow >= x) return step * pow;
	}
	return 10 * pow;
}
