// Caminho relativo: app/web/src/lib/units.ts
// MT-58: the units of the costs in force. Without units, areas and delays are multiples of
// the FA's (A_FA, T_FA); with them, logic gates or logic elements and nanoseconds, as a
// synthesis report gives them. The metrics are sums of the cells in the same units.
import type { CostUnits } from '#lib/core.ts';
import { m } from '#lib/paraglide/messages.js';

export interface UnitNames {
	areaUnit: string;
	delayUnit: string;
}

export function unitNames(u: CostUnits | undefined): UnitNames {
	switch (u) {
		case undefined:
			return { areaUnit: m.units_area_relative(), delayUnit: m.units_delay_relative() };
		case 'gatesNs':
			return { areaUnit: m.units_area_gates(), delayUnit: m.units_delay_ns() };
		case 'leNs':
			return { areaUnit: m.units_area_le(), delayUnit: m.units_delay_ns() };
	}
}
