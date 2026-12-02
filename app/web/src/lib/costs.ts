// Caminho relativo: app/web/src/lib/costs.ts
// GER-12 (MT-45): the cost fields of the settings panel. The core keeps costs in whole
// hundredths of A_FA and T_FA; the panel shows and reads them as decimals, with a comma or
// a point, so "0,3" and "0.3" both mean 30.
import { COST_MAX, COST_MIN, DEFAULT_COSTS, type CostProfile, type Costs } from '#lib/core.ts';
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
 *  most two decimals from 0.01 to `max` (100 by default; 10 000 in absolute units, MT-58). */
export function parseCost(text: string, max = COST_MAX): number | null {
	const t = text.trim().replace(',', '.');
	if (!/^\d+(\.\d{0,2})?$|^\.\d{1,2}$/.test(t)) return null;
	const n = Math.round(Number(t) * 100);
	return n >= COST_MIN && n <= max ? n : null;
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

/** MT-55, MT-56: the sets of costs measured by open synthesis, in hundredths, with their
 *  name as the profile, as the core holds them (`CostProfile::costs`). Each cell was
 *  synthesized alone and divided by the FA of the same flow; each set fixes the
 *  architecture of the 7:3 in the VHDL (docs/estudos/contadores-por-tecnologia, ADR 0006). */
export const MEASURED_KEYS = [
	'asicSky130',
	'fpgaLut6',
	'fpgaLut4',
	'quartusDe2'
] as const satisfies readonly CostProfile[];
export const MEASURED_COSTS: Record<CostProfile, Omit<Required<Costs>, 'units'> & Costs> = {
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
		c315Delay: 478,
		profile: 'asicSky130'
	},
	fpgaLut6: {
		faArea: 100,
		faDelay: 100,
		haArea: 100,
		haDelay: 100,
		c73Area: 250,
		c73Delay: 200,
		c154Area: 750,
		c154Delay: 400,
		c315Area: 1850,
		c315Delay: 600,
		profile: 'fpgaLut6'
	},
	fpgaLut4: {
		faArea: 100,
		faDelay: 100,
		haArea: 100,
		haDelay: 100,
		c73Area: 400,
		c73Delay: 300,
		c154Area: 1150,
		c154Delay: 500,
		c315Area: 2700,
		c315Delay: 700,
		profile: 'fpgaLut4'
	},
	// MT-57: the DE2 in Quartus II 13.0, in hundredths of LE and of ns, with its own FA.
	quartusDe2: {
		faArea: 200,
		faDelay: 86,
		haArea: 200,
		haDelay: 86,
		c73Area: 800,
		c73Delay: 278,
		c154Area: 2200,
		c154Delay: 454,
		c315Area: 5500,
		c315Delay: 570,
		profile: 'quartusDe2',
		units: 'leNs'
	}
};

/** Where the costs in force came from: the convention of spec 00, a measured set, or
 *  values of the user's own. */
export type CostOrigin = 'default' | 'custom' | CostProfile;
export function costOrigin(c: Costs): CostOrigin {
	if (c.profile) return c.profile;
	return isDefaultCosts(c) ? 'default' : 'custom';
}

/** The costs to apply from the fields: they keep the set in force only while every value
 *  is still the set's (the core refuses a set with another value). */
export function keepProfile(next: Costs, current: Costs): Costs {
	const p = current.profile;
	if (!p) return next;
	const set = MEASURED_COSTS[p];
	const same =
		[...COST_KEYS, ...COUNTER_KEYS].every((k) => next[k] === set[k]) && next.units === set.units;
	return same ? { ...next, profile: p } : next;
}
