// Caminho relativo: app/web/src/lib/units.spec.ts
// MT-58: the names of the units of the costs in force, for every area and delay shown.
import { describe, expect, it } from 'vitest';
import { unitNames } from './units.ts';

describe('unitNames (MT-58)', () => {
	it('relative to the FA without units; gates or LE and ns with them', () => {
		expect(unitNames(undefined)).toEqual({ areaUnit: 'A_FA', delayUnit: 'T_FA' });
		expect(unitNames('gatesNs')).toEqual({ areaUnit: 'portas', delayUnit: 'ns' });
		expect(unitNames('leNs')).toEqual({ areaUnit: 'LE', delayUnit: 'ns' });
	});
});
