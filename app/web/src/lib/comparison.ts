// Caminho relativo: app/web/src/lib/comparison.ts
// MT-38: the figures of a solution for the side-by-side comparison, read from its snapshot,
// and the frontier of the non-dominated ones in area and delay. Areas and delays are in
// A_FA and T_FA here (the core gives hundredths).
import type { Snapshot } from '#lib/core.ts';

export interface Figures {
	/** Complete, or the height profile reached. */
	complete: boolean;
	area: number;
	delay: number;
	fa: number;
	ha: number;
	/** Counters 7:3, 15:4 and 31:5 (CMP-20). */
	c73: number;
	c154: number;
	c315: number;
	andGates: number;
	/** Concluded levels before the CPA. */
	levels: number;
	/** Cells of the CPA, one per column it adds; null before the CPA. */
	cpaWidth: number | null;
	/** Cells on some path of maximum delay (CMP-15). */
	critical: number;
	areaDelay: number;
	areaDelay2: number;
}

export function figures(s: Snapshot): Figures {
	const area = s.metrics.area / 100;
	const delay = s.metrics.delay / 100;
	const cpa = s.levels.find((l) => l.cpa);
	return {
		// With a height profile, reaching it is what completes the circuit (AJU-12).
		complete: s.result !== null || s.profile?.reached === true,
		area,
		delay,
		fa: s.metrics.fa,
		ha: s.metrics.ha,
		c73: s.metrics.c73,
		c154: s.metrics.c154,
		c315: s.metrics.c315,
		andGates: s.metrics.andGates,
		levels: s.levels.filter((l) => !l.cpa).length,
		cpaWidth: cpa ? cpa.cells.length : null,
		critical: s.critical.cells.length + s.critical.pending.length,
		areaDelay: area * delay,
		areaDelay2: area * delay * delay
	};
}

/** For each candidate, whether no other complete one has area and delay both at most its
 *  own with at least one smaller; null for an incomplete circuit, outside the frontier. */
export function nonDominated(
	list: { area: number; delay: number; complete: boolean }[]
): (boolean | null)[] {
	return list.map((a) =>
		a.complete
			? !list.some(
					(b) =>
						b.complete &&
						b.area <= a.area &&
						b.delay <= a.delay &&
						(b.area < a.area || b.delay < a.delay)
				)
			: null
	);
}

/** Hundredths divided by 100, and their products, are not exact in binary (0.1 + 0.2 is
 *  not 0.3): figures are compared at a millionth, far below the hundredths shown. */
const settled = (v: number) => Math.round(v * 1e6) / 1e6;

/** What the solutions can be ordered by (AJU-16); `shown` is the order they came in. */
export type SortKey = 'shown' | 'area' | 'delay' | 'areaDelay' | 'levels';
export const SORT_KEYS: SortKey[] = ['shown', 'area', 'delay', 'areaDelay', 'levels'];

/** The indices of `list` in the chosen order: ascending by the figure, a tie keeping the
 *  order they came in. */
export function sortedIndices(
	list: Pick<Figures, 'area' | 'delay' | 'areaDelay' | 'levels'>[],
	key: SortKey
): number[] {
	const indices = list.map((_, i) => i);
	if (key === 'shown') return indices;
	// Array.prototype.sort is stable, so a tie keeps the order they came in.
	return indices.sort((a, b) => settled(list[a][key]) - settled(list[b][key]));
}

/** For each value, whether it is the smallest among the complete circuits; every one of a
 *  tie is. Nothing is marked when the complete circuits all have the same value, since
 *  there is no difference to show. */
export function smallest(values: (number | null)[], complete: boolean[]): boolean[] {
	const kept = values.map((v) => (v === null ? null : settled(v)));
	const known = kept.filter((v, i): v is number => v !== null && complete[i]);
	const least = Math.min(...known);
	const differ = known.some((v) => v !== least);
	return kept.map((v, i) => differ && complete[i] && v === least);
}

/** The difference of a solution's value to the student's, as text: "+2", "−0,5" (with the
 *  minus sign, U+2212), or "=" when they are the same; null when either has no value. */
export function difference(
	value: number | null,
	reference: number | null,
	format: Intl.NumberFormat
): string | null {
	if (value === null || reference === null) return null;
	const d = settled(value - reference);
	if (d === 0) return '=';
	return `${d > 0 ? '+' : '−'}${format.format(Math.abs(d))}`;
}
