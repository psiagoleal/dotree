// Caminho relativo: app/web/src/lib/costs.ts
// GER-12 (MT-45): the cost fields of the settings panel. The core keeps costs in whole
// hundredths of A_FA and T_FA; the panel shows and reads them as decimals, with a comma or
// a point, so "0,3" and "0.3" both mean 30.
import { COST_MAX, COST_MIN, DEFAULT_COSTS, type Costs } from '#lib/core.ts';
import { formatHundredths } from '#lib/levels.ts';

/** The four fields every exercise has, in the panel's order. */
export const COST_KEYS = ['faArea', 'faDelay', 'haArea', 'haDelay'] as const;
export type CostKey = (typeof COST_KEYS)[number];
/** The counters' fields (ADR 0005): blank means the cost of the counter's FA network. */
export const COUNTER_KEYS = [
	'c73Area',
	'c73Delay',
	'c154Area',
	'c154Delay',
	'c315Area',
	'c315Delay'
] as const;
export type CounterKey = (typeof COUNTER_KEYS)[number];

/** What a counter costs without a cost of its own: 4 FA, 3 deep; 11 FA, 5 deep; 26 FA, 9
 *  deep. */
export function networkCost(c: Costs, k: CounterKey): number {
	const times = { c73Area: 4, c73Delay: 3, c154Area: 11, c154Delay: 5, c315Area: 26, c315Delay: 9 }[
		k
	];
	return times * (k.endsWith('Area') ? c.faArea : c.faDelay);
}

/** The cost in force for a counter field: its own, or its network's. */
export function counterCost(c: Costs, k: CounterKey): number {
	return c[k] ?? networkCost(c, k);
}

/** A decimal typed by the user, in whole hundredths; null when it is not a number with at
 *  most two decimals from 0.01 to 100. */
export function parseCost(text: string): number | null {
	const t = text.trim().replace(',', '.');
	if (!/^\d+(\.\d{0,2})?$|^\.\d{1,2}$/.test(t)) return null;
	const n = Math.round(Number(t) * 100);
	return n >= COST_MIN && n <= COST_MAX ? n : null;
}

/** The text of a field: 30 -> "0,3" in Portuguese, "0.3" in English. */
export function costText(n: number, locale: string): string {
	return formatHundredths(n, locale).replace(/\s/g, '');
}

export function isDefaultCosts(c: Costs): boolean {
	return (
		COST_KEYS.every((k) => c[k] === DEFAULT_COSTS[k]) &&
		COUNTER_KEYS.every((k) => c[k] === undefined)
	);
}

/** MT-55: costs measured by open synthesis, in A_FA and T_FA, each cell synthesized alone and
 *  divided by the FA of the same flow (docs/estudos/contadores-por-tecnologia). ASIC: sky130
 *  hd, typical corner, Yosys and ABC mapping by delay with sizing; each counter is its
 *  fastest proven structure (the 7:3 without FA). FPGA: LUTs and LUT levels of Yosys
 *  (Xilinx LUT6 and iCE40 LUT4, no carry chain); each counter is its smallest mapping. */
export const MEASURED_KEYS = ['asicSky130', 'fpgaLut6', 'fpgaLut4'] as const;
export type MeasuredKey = (typeof MEASURED_KEYS)[number];
export const MEASURED_COSTS: Record<MeasuredKey, Required<Costs>> = {
	asicSky130: {
		faArea: 100,
		faDelay: 100,
		haArea: 87,
		haDelay: 52,
		c73Area: 620,
		c73Delay: 169,
		c154Area: 2080,
		c154Delay: 306,
		c315Area: 4686,
		c315Delay: 478
	},
	fpgaLut6: {
		faArea: 100,
		faDelay: 100,
		haArea: 100,
		haDelay: 100,
		c73Area: 250,
		c73Delay: 200,
		c154Area: 800,
		c154Delay: 400,
		c315Area: 1950,
		c315Delay: 600
	},
	fpgaLut4: {
		faArea: 100,
		faDelay: 100,
		haArea: 100,
		haDelay: 100,
		c73Area: 400,
		c73Delay: 300,
		c154Area: 1350,
		c154Delay: 500,
		c315Area: 2950,
		c315Delay: 700
	}
};
