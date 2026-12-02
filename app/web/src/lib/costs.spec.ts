// Caminho relativo: app/web/src/lib/costs.spec.ts
import { describe, expect, it } from 'vitest';
import { COST_MAX, COST_MAX_ABSOLUTE, COST_MIN, DEFAULT_COSTS } from './core';
import {
	COST_KEYS,
	COUNTER_KEYS,
	MEASURED_COSTS,
	MEASURED_KEYS,
	costOrigin,
	costText,
	isDefaultCosts,
	keepProfile,
	parseCost
} from './costs';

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

	it('MT-58: in absolute units, up to 10 000', () => {
		expect(parseCost('130', COST_MAX_ABSOLUTE)).toBe(13_000);
		expect(parseCost('10000', COST_MAX_ABSOLUTE)).toBe(1_000_000);
		expect(parseCost('10000,01', COST_MAX_ABSOLUTE)).toBeNull();
		expect(parseCost('130')).toBeNull();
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

describe('MEASURED_COSTS (GER-12, MT-55, MT-56)', () => {
	it('are the sets of the core, each with its name as the profile', () => {
		// docs/estudos/contadores-por-tecnologia, last lines of tabela.py; the core test
		// cost_profiles holds the same numbers.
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
			c315Delay: 478,
			profile: 'asicSky130'
		});
		expect(MEASURED_COSTS.fpgaLut6).toEqual({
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
		});
		expect(MEASURED_COSTS.fpgaLut4).toEqual({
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
		});
	});

	it('are all inside the range of a cost, and none is the default', () => {
		for (const c of Object.values(MEASURED_COSTS)) {
			for (const k of [...COST_KEYS, ...COUNTER_KEYS]) {
				expect(c[k]).toBeGreaterThanOrEqual(COST_MIN);
				expect(c[k]).toBeLessThanOrEqual(COST_MAX);
			}
			expect(isDefaultCosts(c)).toBe(false);
		}
		expect(Object.keys(MEASURED_COSTS)).toEqual(MEASURED_KEYS);
	});
});

describe('costOrigin and keepProfile (MT-56)', () => {
	it('names where the costs came from', () => {
		expect(costOrigin(DEFAULT_COSTS)).toBe('default');
		expect(costOrigin(MEASURED_COSTS.fpgaLut4)).toBe('fpgaLut4');
		expect(costOrigin({ ...DEFAULT_COSTS, haArea: 70 })).toBe('custom');
		// The values of a set without its name are one's own costs.
		const bare = { ...MEASURED_COSTS.asicSky130, profile: undefined };
		expect(costOrigin(bare)).toBe('custom');
	});

	it('keeps the set only when the values applied are still its values', () => {
		const bare = { ...MEASURED_COSTS.fpgaLut6, profile: undefined };
		expect(keepProfile(bare, MEASURED_COSTS.fpgaLut6)).toEqual(MEASURED_COSTS.fpgaLut6);
		const edited = { ...bare, c73Area: 300 };
		expect(keepProfile(edited, MEASURED_COSTS.fpgaLut6)).toEqual(edited);
		expect(keepProfile(bare, DEFAULT_COSTS)).toEqual(bare);
		expect(keepProfile(bare, MEASURED_COSTS.fpgaLut4)).toEqual(bare);
	});
});
