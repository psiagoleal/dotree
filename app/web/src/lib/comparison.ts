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
