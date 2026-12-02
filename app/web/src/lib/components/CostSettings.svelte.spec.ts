// Caminho relativo: app/web/src/lib/components/CostSettings.svelte.spec.ts
// GER-12 (MT-45): the cost panel inside the compression, driving the real core with R1.
import { beforeAll, describe, expect, it } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Compression from './Compression.svelte';
import CostSettings from './CostSettings.svelte';
import { DEFAULT_COSTS, loadCore, type Core } from '#lib/core.ts';
import { MEASURED_COSTS } from '#lib/costs.ts';
import { DOCS, studySet } from '#lib/docs.ts';
import { EXAMPLES } from '#lib/expression.ts';
import { formOn, r2Levels } from '#lib/testing/r2.ts';

let core: Core;
const r1 = EXAMPLES.find((e) => e.id === 'r1')!;
const R1_WIDTH = { outputWidth: 7, vMax: '79', widthRevealed: false };

beforeAll(async () => {
	core = await loadCore();
});

const metrics = () => page.getByTestId('metrics');
const field = (name: string) => page.getByRole('textbox', { name, exact: true });

async function setField(name: string, value: string) {
	await field(name).fill(value);
}

async function openCosts() {
	await page.getByTestId('costs-summary').click();
}

describe('CostSettings (GER-12)', () => {
	it('starts with the default costs, shown in the summary', async () => {
		render(Compression, {
			session: core.openSession(r1.expression, r1.widths),
			view: 'dots',
			...R1_WIDTH
		});
		await expect
			.element(page.getByTestId('costs-summary'))
			.toHaveTextContent('FA: área 1, atraso 1 · HA: área 0,5, atraso 0,5');
		await openCosts();
		await expect.element(field('Área do HA')).toHaveValue('0,5');
		await expect.element(page.getByRole('button', { name: 'Restaurar o padrão' })).toBeDisabled();
	});

	it('R2 under FA 1,2 / 1 and HA 0,7 / 0,5: 13 FA + 4 HA = 18,4 A_FA; restore gives 15 back', async () => {
		// R2: 13 FA, 4 HA, 15 A_FA, 6 T_FA (spec 00); the delay keeps FA 1 and HA 0.5.
		const session = r2Levels(core, 3);
		session.closeWithCpa();
		render(Compression, { session, view: 'dots', ...R1_WIDTH });
		await expect.element(metrics()).toHaveTextContent(/Área\s*15\s/);
		await openCosts();
		await setField('Área do FA', '1,2');
		await setField('Área do HA', '0.7');
		await page.getByRole('button', { name: 'Aplicar custos' }).click();
		await expect.element(metrics()).toHaveTextContent(/Área\s*18,4/);
		await expect.element(metrics()).toHaveTextContent(/Atraso\s*6\s/);
		expect(session.costs()).toEqual({ faArea: 120, faDelay: 100, haArea: 70, haDelay: 50 });
		await expect.element(page.getByText('alterados')).toBeVisible();
		// Not an undo step: undo removes the CPA, not the costs.
		await page.getByRole('button', { name: 'Desfazer' }).click();
		expect(session.costs().faArea).toBe(120);
		await page.getByRole('button', { name: 'Refazer' }).click();

		await page.getByRole('button', { name: 'Restaurar o padrão' }).click();
		await expect.element(metrics()).toHaveTextContent(/Área\s*15\s/);
		await expect.element(field('Área do FA')).toHaveValue('1');
		expect(session.costs()).toEqual(DEFAULT_COSTS);
	});

	it('a faster FA moves the critical path to the HA branch (hand case of the core)', async () => {
		// A + B + C + 2(D + E), widths 1: FA 1 on column 0, HA 2 on column 1, then the CPA's
		// HA 3 and HA 4. Default: 2 T_FA through FA 1. With FA delay 0,4: HA 3 waits for s2
		// (0,5), ends at 1, and HA 4 at 1,5; the critical path now goes through HA 2.
		const session = core.openSession('A+B+C+2(D+E)', { A: 1, B: 1, C: 1, D: 1, E: 1 });
		formOn(session, 0, ['a0', 'b0', 'c0']);
		formOn(session, 1, ['d0', 'e0']);
		session.concludeLevel();
		session.closeWithCpa();
		render(Compression, { session, view: 'dots', outputWidth: 3, vMax: '7', widthRevealed: true });
		await expect.element(metrics()).toHaveTextContent(/Atraso\s*2\s/);
		expect(session.snapshot().critical.cells).toEqual([1, 3, 4]);
		await openCosts();
		await setField('Atraso do FA', '0,4');
		await userEvent.keyboard('{Enter}');
		await expect.element(metrics()).toHaveTextContent(/Atraso\s*1,5/);
		expect(session.snapshot().critical.cells).toEqual([2, 3, 4]);
		await page.getByRole('button', { name: 'Destacar caminho crítico' }).click();
		await expect
			.element(page.getByRole('group', { name: 'HA 2, no caminho crítico' }))
			.toBeVisible();
	});

	it('refuses a cost out of range or with three decimals, naming the field, and changes nothing', async () => {
		const session = core.openSession(r1.expression, r1.widths);
		render(Compression, { session, view: 'dots', ...R1_WIDTH });
		await openCosts();
		await setField('Área do FA', '0');
		await setField('Atraso do HA', '0,125');
		await page.getByRole('button', { name: 'Aplicar custos' }).click();
		await expect
			.element(page.getByRole('alert'))
			.toHaveTextContent(
				'Use números de 0,01 a 100, com até duas casas decimais: Área do FA, Atraso do HA.'
			);
		await expect.element(field('Área do FA')).toHaveAttribute('aria-invalid', 'true');
		expect(session.costs()).toEqual(DEFAULT_COSTS);
		expect(session.helpLog().hints).toBe(0);
	});
	it('MT-55: a button applies the costs measured for FPGA LUT6, and restore brings the default back', async () => {
		const session = core.openSession(r1.expression, r1.widths);
		render(Compression, { session, view: 'dots', ...R1_WIDTH });
		await openCosts();
		await expect.element(page.getByText('Custos medidos por síntese:')).toBeVisible();
		await page.getByRole('button', { name: 'FPGA com LUT6' }).click();
		expect(session.costs()).toEqual(MEASURED_COSTS.fpgaLut6);
		await expect
			.element(page.getByTestId('costs-summary'))
			.toHaveTextContent(
				'FA: área 1, atraso 1 · HA: área 1, atraso 1 · 7:3: área 2,5, atraso 2 · 15:4: área 7,5, atraso 4 · 31:5: área 18,5, atraso 6'
			);
		await expect.element(field('Área do 7:3')).toHaveValue('2,5');
		// MT-56: the badge and the origin say where the values came from.
		await expect
			.element(page.getByTestId('costs-badge'))
			.toHaveTextContent('medidos: FPGA com LUT6');
		await expect
			.element(page.getByTestId('costs-origin'))
			.toHaveTextContent(/Origem: medidos por síntese aberta, FPGA com LUT6: FPGA Xilinx com LUT6/);
		await expect
			.element(page.getByRole('link', { name: 'Como este conjunto foi medido' }))
			.toHaveAttribute('href', studySet('fpgaLut6'));
		await expect
			.element(page.getByRole('button', { name: 'FPGA com LUT6' }))
			.toHaveAttribute('aria-pressed', 'true');
		await expect
			.element(page.getByRole('button', { name: 'FPGA com LUT4' }))
			.toHaveAttribute('aria-pressed', 'false');

		await page.getByRole('button', { name: 'ASIC sky130, rápido' }).click();
		expect(session.costs()).toEqual(MEASURED_COSTS.asicSky130);
		await expect.element(field('Atraso do 15:4')).toHaveValue('3,06');
		// The set in force, clicked again, also throws away what was typed and not applied.
		await setField('Área do 7:3', '9');
		await page.getByRole('button', { name: 'ASIC sky130, rápido' }).click();
		await expect.element(field('Área do 7:3')).toHaveValue('6,2');
		await page.getByRole('button', { name: 'FPGA com LUT4' }).click();
		expect(session.costs()).toEqual(MEASURED_COSTS.fpgaLut4);

		await page.getByRole('button', { name: 'Restaurar o padrão' }).click();
		expect(session.costs()).toEqual(DEFAULT_COSTS);
		await expect.element(field('Área do 7:3')).toHaveValue('');
	});

	it('MT-57: the DE2 set in Quartus applies in LE and ns, and says where it came from', async () => {
		// R2: 13 FA and 4 HA, all of 2 LE: 34 LE.
		const session = r2Levels(core, 3);
		session.closeWithCpa();
		render(Compression, { session, view: 'dots', ...R1_WIDTH });
		await openCosts();
		await page.getByRole('button', { name: 'Quartus, DE2' }).click();
		expect(session.costs()).toEqual(MEASURED_COSTS.quartusDe2);
		expect(session.costs().units).toBe('leNs');
		await expect.element(metrics()).toHaveTextContent(/Área\s*34\s*LE/);
		await expect.element(metrics()).toHaveTextContent(/Atraso\s*[\d,]+\s*ns/);
		await expect.element(field('Atraso do FA')).toHaveValue('0,86');
		await expect.element(page.getByRole('combobox', { name: 'Unidades' })).toHaveValue('leNs');
		await expect
			.element(page.getByTestId('costs-badge'))
			.toHaveTextContent('medidos: Quartus, DE2');
		await expect
			.element(page.getByTestId('costs-origin'))
			.toHaveTextContent(/^Origem: medidos no Quartus II 13\.0 para a DE2/);
		await expect
			.element(page.getByRole('link', { name: 'Como este conjunto foi medido' }))
			.toHaveAttribute('href', studySet('quartusDe2'));
		// The same numbers in A_FA are not the set: they become the user's own.
		await page.getByRole('combobox', { name: 'Unidades' }).selectOptions('relative');
		await page.getByRole('button', { name: 'Aplicar custos' }).click();
		expect(session.costs().profile).toBeUndefined();
		expect(session.costs().units).toBeUndefined();
	});

	it('MT-55: the measured buttons are off below 768 px, like the fields', async () => {
		render(CostSettings, { costs: DEFAULT_COSTS, onchange: () => true, readOnly: true });
		await openCosts();
		await expect.element(page.getByRole('button', { name: 'FPGA com LUT6' })).toBeDisabled();
	});
	it('MT-56: applying the values of the set in force keeps it; editing one makes them your own', async () => {
		const session = core.openSession(r1.expression, r1.widths);
		render(Compression, { session, view: 'dots', ...R1_WIDTH });
		await openCosts();
		await expect.element(page.getByTestId('costs-origin')).toHaveTextContent(/Origem: o padrão/);
		await expect
			.element(page.getByRole('link', { name: 'Convenção de custo (spec 00)' }))
			.toHaveAttribute('href', DOCS.costConvention);
		await expect
			.element(page.getByRole('link', { name: 'Estudo completo dos custos medidos' }))
			.toHaveAttribute('href', DOCS.study);
		await page.getByRole('button', { name: 'ASIC sky130, rápido' }).click();
		await page.getByRole('button', { name: 'Aplicar custos' }).click();
		expect(session.costs()).toEqual(MEASURED_COSTS.asicSky130);

		await setField('Área do HA', '0,9');
		await page.getByRole('button', { name: 'Aplicar custos' }).click();
		const bare = { ...MEASURED_COSTS.asicSky130, profile: undefined };
		expect(session.costs()).toEqual({ ...bare, haArea: 90 });
		await expect.element(page.getByText('alterados')).toBeVisible();
		await expect
			.element(page.getByTestId('costs-origin'))
			.toHaveTextContent('Origem: valores digitados por você. O VHDL usa as redes de FA.');
		await expect
			.element(page.getByRole('button', { name: 'ASIC sky130, rápido' }))
			.toHaveAttribute('aria-pressed', 'false');
	});

	it('MT-58: costs in gates and ns are summed in those units, everywhere they show', async () => {
		// R2: 13 FA and 4 HA; with FA 5 gates and 0,86 ns and HA 2 gates and 0,86 ns,
		// 13 × 5 + 4 × 2 = 73 gates; 6 FA deep in T_FA... the delays follow the readiness.
		const session = r2Levels(core, 3);
		session.closeWithCpa();
		render(Compression, { session, view: 'dots', ...R1_WIDTH });
		await openCosts();
		const units = page.getByRole('combobox', { name: 'Unidades' });
		await expect.element(units).toHaveValue('relative');
		await units.selectOptions('gatesNs');
		await expect
			.element(
				page.getByText('Trocar a unidade não converte os valores: digite os de cada célula.')
			)
			.toBeVisible();
		await setField('Área do FA', '5');
		await setField('Atraso do FA', '0,86');
		await setField('Área do HA', '2');
		await setField('Atraso do HA', '0,86');
		await page.getByRole('button', { name: 'Aplicar custos' }).click();
		await expect.element(metrics()).toHaveTextContent(/Área\s*73\s*portas/);
		await expect.element(metrics()).toHaveTextContent(/Atraso\s*[\d,]+\s*ns/);
		expect(session.costs()).toEqual({
			faArea: 500,
			faDelay: 86,
			haArea: 200,
			haDelay: 86,
			units: 'gatesNs'
		});
		// Absolute values go above 100: a 7:3 of 130 gates.
		await setField('Área do 7:3', '130');
		await page.getByRole('button', { name: 'Aplicar custos' }).click();
		expect(session.costs().c73Area).toBe(13_000);
		// Back to the FA's units: 130 is above 100 there, and is refused.
		await units.selectOptions('relative');
		await page.getByRole('button', { name: 'Aplicar custos' }).click();
		await expect.element(page.getByRole('alert')).toHaveTextContent(/Área do FA|Área do 7:3/);
		expect(session.costs().units).toBe('gatesNs');
	});

	it('MT-58: LE and ns show in the column headers, and restore goes back to A_FA', async () => {
		const session = r2Levels(core, 3);
		session.closeWithCpa();
		render(Compression, { session, view: 'dots', ...R1_WIDTH });
		await openCosts();
		await page.getByRole('combobox', { name: 'Unidades' }).selectOptions('leNs');
		const costs = page.getByTestId('costs');
		await expect.element(costs).toHaveTextContent(/Área \(LE\)/);
		await expect.element(costs).toHaveTextContent(/Atraso \(ns\)/);
		await setField('Área do FA', '2');
		await page.getByRole('button', { name: 'Aplicar custos' }).click();
		await expect.element(metrics()).toHaveTextContent(/LE/);
		await page.getByRole('button', { name: 'Restaurar o padrão' }).click();
		expect(session.costs()).toEqual(DEFAULT_COSTS);
		await expect.element(page.getByRole('combobox', { name: 'Unidades' })).toHaveValue('relative');
	});

	it('MT-56: each set and each column says what it is in a tooltip', async () => {
		render(CostSettings, { costs: DEFAULT_COSTS, onchange: () => true });
		await openCosts();
		await expect
			.element(page.getByRole('button', { name: 'ASIC sky130, rápido' }))
			.toHaveAttribute('title', expect.stringContaining('sky130 hd, canto típico'));
		await expect
			.element(page.getByText('Atraso (TFA)'))
			.toHaveAttribute('title', 'Atraso em múltiplos do atraso de um FA (T_FA)');
	});
});
