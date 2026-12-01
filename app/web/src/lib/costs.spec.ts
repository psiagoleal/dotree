// Caminho relativo: app/web/src/lib/costs.spec.ts
import { describe, expect, it } from 'vitest';
import { COST_MAX, COST_MIN, DEFAULT_COSTS } from './core';
import { MEASURED_COSTS, MEASURED_KEYS, costText, isDefaultCosts, parseCost } from './costs';

describe('parseCost (GER-12)', () => {
	it('reads decimals with a comma or a point, in hundredths', () => {
		expect(parseCost('1')).toBe(100);
		expect(parseCost('0,5')).toBe(50);
		expect(parseCost('0.3')).toBe(30);
		expect(parseCost(' 1,25 ')).toBe(125);
		expect(parseCost(',75')).toBe(75);
		expect(parseCost('0.01')).toBe(1);
		expect(parseCost('100')).toBe(10_000);
		expect(parseCost('2.')).toBe(200);
	});

	it('refuses what is not a cost from 0.01 to 100 with at most two decimals', () => {
		for (const bad of [
			'',
			' ',
			'0',
			'0,00',
			'0.001',
			'1,234',
			'100.01',
			'101',
			'-1',
			'a',
			'1e2',
			'1,2,3',
			'.'
		])
			expect(parseCost(bad), bad).toBeNull();
	});
});

describe('costText', () => {
	it('writes hundredths in the locale, without trailing zeros', () => {
		expect(costText(30, 'pt-br')).toBe('0,3');
		expect(costText(125, 'en')).toBe('1.25');
		expect(costText(10_000, 'pt-br')).toBe('100');
		expect(parseCost(costText(1234, 'pt-br'))).toBe(1234);
	});
});

describe('isDefaultCosts', () => {
	it('is true only for FA 1 / 1 and HA 0.5 / 0.5', () => {
		expect(isDefaultCosts(DEFAULT_COSTS)).toBe(true);
		expect(isDefaultCosts({ ...DEFAULT_COSTS, haDelay: 51 })).toBe(false);
	});
});

describe('MEASURED_COSTS (GER-12, MT-55)', () => {
	it('are the study tables, each cell over the FA of the same flow', () => {
		// docs/estudos/contadores-por-tecnologia: ASIC by delay (r6), the fastest proven
		// structure of each counter; FPGA by the smallest number of LUTs.
		expect(MEASURED_COSTS.asicSky130).toEqual({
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
		});
		expect(MEASURED_COSTS.fpgaLut6).toEqual({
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
		});
		expect(MEASURED_COSTS.fpgaLut4).toEqual({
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
		});
	});

	it('are all inside the range of a cost, and none is the default', () => {
		for (const c of Object.values(MEASURED_COSTS)) {
			for (const v of Object.values(c)) {
				expect(v).toBeGreaterThanOrEqual(COST_MIN);
				expect(v).toBeLessThanOrEqual(COST_MAX);
			}
			expect(isDefaultCosts(c)).toBe(false);
		}
		expect(Object.keys(MEASURED_COSTS)).toEqual(MEASURED_KEYS);
	});
});
