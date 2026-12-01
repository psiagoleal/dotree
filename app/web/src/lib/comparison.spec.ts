// Caminho relativo: app/web/src/lib/comparison.spec.ts
// MT-38: the frontier of the non-dominated solutions (figures() runs against the real core
// in Comparison.svelte.spec.ts, in the browser). MT-51: the order, the smallest value of a
// row and the difference to the student's circuit (AJU-16).
import { describe, expect, it } from 'vitest';
import { difference, nonDominated, smallest, sortedIndices } from './comparison.ts';

describe('nonDominated (MT-38)', () => {
	const point = (area: number, delay: number, complete = true) => ({ area, delay, complete });

	it('R1: Wallace (14.5; 6) dominates the student (15; 6) and Dadda (17; 7)', () => {
		expect(nonDominated([point(15, 6), point(17, 7), point(14.5, 6)])).toEqual([
			false,
			false,
			true
		]);
	});

	it('a trade-off keeps both; equal points do not dominate each other', () => {
		expect(nonDominated([point(15, 6), point(14.5, 6.5)])).toEqual([true, true]);
		expect(nonDominated([point(15, 6), point(15, 6)])).toEqual([true, true]);
	});

	it('an incomplete circuit is out of the frontier and does not dominate', () => {
		expect(nonDominated([point(1, 1, false), point(15, 6)])).toEqual([null, true]);
	});
});

describe('sortedIndices (MT-51, AJU-16)', () => {
	// R1: Dadda (17; 7), Parhami (15,5; 7), Wallace (14,5; 6), as they come.
	const f = (area: number, delay: number, levels: number) => ({
		area,
		delay,
		levels,
		areaDelay: area * delay
	});
	const r1 = [f(17, 7, 4), f(15.5, 7, 4), f(14.5, 6, 4)];

	it('as they come, or ascending by the chosen figure', () => {
		expect(sortedIndices(r1, 'shown')).toEqual([0, 1, 2]);
		expect(sortedIndices(r1, 'area')).toEqual([2, 1, 0]);
		expect(sortedIndices(r1, 'areaDelay')).toEqual([2, 1, 0]);
	});

	it('a tie keeps the order they came in', () => {
		expect(sortedIndices(r1, 'delay')).toEqual([2, 0, 1]);
		expect(sortedIndices(r1, 'levels')).toEqual([0, 1, 2]);
		expect(sortedIndices([f(0.1 + 0.2, 1, 1), f(0.3, 1, 1)], 'area')).toEqual([0, 1]);
	});
});

describe('smallest (MT-51, AJU-16)', () => {
	it('marks the smallest among the complete, every one of a tie', () => {
		expect(smallest([15, 17, 14.5], [true, true, true])).toEqual([false, false, true]);
		expect(smallest([6, 7, 6], [true, true, true])).toEqual([true, false, true]);
	});

	it('an incomplete circuit or a missing value is never the smallest', () => {
		expect(smallest([1, 17, 14.5], [false, true, true])).toEqual([false, false, true]);
		expect(smallest([null, 6, 3], [true, true, true])).toEqual([false, false, true]);
	});

	it('marks nothing when there is no difference to show', () => {
		expect(smallest([13, 13, 13], [true, true, true])).toEqual([false, false, false]);
		expect(smallest([13], [true])).toEqual([false]);
		expect(smallest([2, 13], [false, true])).toEqual([false, false]);
	});
});

describe('difference (MT-51, AJU-16)', () => {
	const pt = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 2 });

	it('the sign and the size of the difference to the student, or that it is the same', () => {
		expect(difference(17, 15, pt)).toBe('+2');
		expect(difference(14.5, 15, pt)).toBe('\u22120,5');
		expect(difference(6, 6, pt)).toBe('=');
		expect(difference(108.5, 90, pt)).toBe('+18,5');
		// Hundredths divided by 100 are not exact in binary.
		expect(difference(0.3, 0.1 + 0.2, pt)).toBe('=');
		expect(smallest([0.3, 0.1 + 0.2, 1], [true, true, true])).toEqual([true, true, false]);
	});

	it('nothing when either side has no value', () => {
		expect(difference(3, null, pt)).toBeNull();
		expect(difference(null, 6, pt)).toBeNull();
	});
});
