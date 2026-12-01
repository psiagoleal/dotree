// Caminho relativo: app/web/src/lib/components/Comparison.svelte.spec.ts
// MT-38: the comparison on R1 (spec 00), against the real core: the figures of each
// solution, computed by hand from their metrics, and nothing shown before it was revealed.
import { beforeAll, describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Comparison from './Comparison.svelte';
import { figures } from '#lib/comparison.ts';
import { loadCore, type CompressionSession, type Core, type Method } from '#lib/core.ts';
import { R1, r2, r2Levels } from '#lib/testing/r2.ts';

let core: Core;

beforeAll(async () => {
	core = await loadCore();
});

function solutionSnap(method: Method) {
	const s = core.openSession(R1.expression, R1.widths);
	const sol = s.solution(false, method);
	try {
		return sol.snapshot();
	} finally {
		sol.free();
		s.free();
	}
}

async function show(session: CompressionSession) {
	return render(Comparison, { session, snap: session.snapshot(), helps: session.helpLog() });
}

function cells(container: HTMLElement, testid: string): string[][] {
	return [...container.querySelectorAll(`[data-testid="${testid}"] tr`)].map((r) =>
		[...r.querySelectorAll('th, td')].map((c) => c.textContent?.trim() ?? '')
	);
}

describe('figures (MT-38)', () => {
	it('R1: the student (R2), Dadda and Wallace, as computed by hand from their metrics', () => {
		expect(figures(r2(core).snapshot())).toEqual({
			complete: true,
			area: 15,
			delay: 6,
			fa: 13,
			ha: 4,
			c73: 0,
			c154: 0,
			c315: 0,
			andGates: 13,
			levels: 3,
			cpaWidth: 6,
			critical: 12,
			areaDelay: 90,
			areaDelay2: 540
		});
		expect(figures(solutionSnap('dadda'))).toMatchObject({
			complete: true,
			area: 17,
			delay: 7,
			fa: 13,
			ha: 8,
			c73: 0,
			c154: 0,
			c315: 0,
			andGates: 13,
			levels: 4,
			cpaWidth: 6,
			areaDelay: 119,
			areaDelay2: 833
		});
		expect(figures(solutionSnap('wallace'))).toMatchObject({
			complete: true,
			area: 14.5,
			delay: 6,
			fa: 13,
			ha: 3,
			c73: 0,
			c154: 0,
			c315: 0,
			andGates: 13,
			levels: 4,
			cpaWidth: 3,
			areaDelay: 87,
			areaDelay2: 522
		});
	});

	it('an incomplete circuit counts its concluded tree levels and has no CPA yet', () => {
		expect(figures(r2Levels(core, 2).snapshot())).toMatchObject({
			complete: false,
			levels: 2,
			cpaWidth: null
		});
	});
});

describe('Comparison (MT-38, GER-01)', () => {
	it('shows nothing of a solution before it was revealed, and counts nothing', async () => {
		const session = r2(core);
		const log = session.helpLog();
		const { container } = await show(session);
		await expect.element(page.getByTestId('comparison-empty')).toBeVisible();
		expect(container.querySelector('table')).toBeNull();
		expect(session.helpLog()).toEqual(log);
	});

	it('R1: the student, Dadda and Wallace side by side; only Wallace is non-dominated', async () => {
		const session = r2(core);
		session.solution(false, 'dadda').free();
		session.solution(false, 'wallace').free();
		const log = session.helpLog();
		const { container } = await show(session);
		expect(cells(container, 'comparison-table')).toEqual([
			['Medida', 'Seu circuito', 'Dadda (clássico)', 'Wallace'],
			['Área (A_FA)', '15', '17', '14,5'],
			['Atraso (T_FA)', '6', '7', '6'],
			['FA', '13', '13', '13'],
			['HA', '4', '8', '3'],
			['AND', '13', '13', '13'],
			['Níveis antes do CPA', '3', '4', '4'],
			['Largura do CPA (bits)', '6', '6', '3'],
			['Células no caminho crítico', '12', expect.any(String), expect.any(String)],
			['Área × atraso', '90', '119', '87'],
			['Área × atraso²', '540', '833', '522'],
			['Não dominada', 'não', 'não', 'sim']
		]);
		await expect.element(page.getByText(/^Dadda clássico: HA quando/)).toBeVisible();
		// Only step 1 was revealed: no height table of a solution yet.
		expect(container.querySelector('[data-testid^="height-table-"]')).toBeNull();
		expect(session.helpLog()).toEqual(log);
	});

	it('follows new costs: with an HA as large as an FA, area = FA + HA (GER-12)', async () => {
		const session = r2(core);
		session.solution(false, 'dadda').free();
		session.solution(false, 'wallace').free();
		const { container, rerender } = await show(session);
		expect(session.setCosts({ faArea: 100, faDelay: 100, haArea: 100, haDelay: 50 })).toBe(true);
		await rerender({ snap: session.snapshot() });
		// Student 13 + 4, Dadda 13 + 8, Wallace 13 + 3; delays keep HA 0,5.
		const rows = cells(container, 'comparison-table');
		expect(rows[1]).toEqual(['Área (A_FA)', '17', '21', '16']);
		expect(rows[2]).toEqual(['Atraso (T_FA)', '6', '7', '6']);
	});

	it('R1: Dadda (Parhami) gets its own column, computed by hand (AJU-13)', async () => {
		const session = r2(core);
		session.solution(false, 'parhami').free();
		session.solution(false, 'wallace').free();
		const { container } = await show(session);
		const rows = cells(container, 'comparison-table');
		expect(rows[0]).toEqual(['Medida', 'Seu circuito', 'Dadda (Parhami)', 'Wallace']);
		expect(rows.map((r) => r[2])).toEqual([
			'Dadda (Parhami)',
			'15,5',
			'7',
			'13',
			'5',
			'13',
			'4',
			'5',
			expect.any(String),
			'108,5',
			'759,5',
			'não'
		]);
	});

	it('a solution whose levels were revealed brings its height table; the other is missing', async () => {
		const session = r2Levels(core, 2);
		session.solution(false, 'wallace').free();
		session.solution(true, 'wallace').free();
		const { container } = await show(session);
		expect(cells(container, 'comparison-table')[0]).toEqual([
			'Medida',
			'Seu circuito (incompleto)',
			'Wallace'
		]);
		expect(cells(container, 'comparison-table').at(-1)).toEqual(['Não dominada', '—', 'sim']);
		await expect
			.element(
				page.getByText('A solução de Dadda entra aqui depois que você pedir as métricas dela.')
			)
			.toBeVisible();
		expect(cells(container, 'height-table-wallace').slice(1)).toEqual([
			['0', '0', '0', '1', '2', '5', '7', '5', '4', '0'],
			['1', '0', '0', '1', '3', '5', '4', '3', '4', '0'],
			['2', '0', '0', '2', '2', '4', '3', '1', '2', '0'],
			['3', '0', '0', '2', '3', '3', '1', '1', '2', '1'],
			['4 (CPA)', '0', '1', '2', '2', '1', '1', '1', '1', '2'],
			['Resultado', '1', '1', '1', '1', '1', '1', '1', '—', '—']
		]);
		await expect
			.element(
				page.getByRole('button', { name: 'Baixar alturas da solução de Wallace (Markdown)' })
			)
			.toBeVisible();
	});
});

describe('Comparison: columns, order and differences (MT-51, AJU-16)', () => {
	/** R1: the student (R2) with Dadda, Parhami and Wallace revealed, step 1 only. */
	async function all() {
		const session = r2(core);
		for (const method of ['dadda', 'parhami', 'wallace'] as const)
			session.solution(false, method).free();
		const log = session.helpLog();
		const rendered = await show(session);
		return { session, log, ...rendered };
	}
	const head = (container: HTMLElement) => cells(container, 'comparison-table')[0];
	const row = (container: HTMLElement, label: string) =>
		cells(container, 'comparison-table').find((r) => r[0] === label);
	/** Which cells of a row are marked as the smallest. */
	const bold = (container: HTMLElement, label: string) =>
		[...container.querySelectorAll('[data-testid="comparison-table"] tr')]
			.find((r) => r.querySelector('th')?.textContent?.trim() === label)!
			.querySelectorAll('td')
			.values()
			.map((c) => c.classList.contains('best'))
			.toArray();

	it('hides a solution and orders the rest by a figure; the student stays first', async () => {
		const { session, log, container } = await all();
		expect(head(container)).toEqual([
			'Medida',
			'Seu circuito',
			'Dadda (clássico)',
			'Dadda (Parhami)',
			'Wallace'
		]);
		await page
			.getByRole('group', { name: 'Circuitos na tabela' })
			.getByLabelText('Dadda (Parhami)')
			.click();
		await expect
			.poll(() => head(container))
			.toEqual(['Medida', 'Seu circuito', 'Dadda (clássico)', 'Wallace']);
		await page.getByLabelText('Ordenar as soluções por').selectOptions('área');
		await expect
			.poll(() => head(container))
			.toEqual(['Medida', 'Seu circuito', 'Wallace', 'Dadda (clássico)']);
		expect(row(container, 'Área (A_FA)')).toEqual(['Área (A_FA)', '15', '14,5', '17']);
		expect(row(container, 'Não dominada')).toEqual(['Não dominada', 'não', 'sim', 'não']);
		// Back again, in the order they were asked for.
		await page.getByLabelText('Dadda (Parhami)').click();
		await page
			.getByLabelText('Ordenar as soluções por')
			.selectOptions('ordem em que foram pedidas');
		await expect
			.poll(() => head(container))
			.toEqual(['Medida', 'Seu circuito', 'Dadda (clássico)', 'Dadda (Parhami)', 'Wallace']);
		expect(session.helpLog()).toEqual(log);
	});

	it('marks the smallest value of each cost row among the circuits shown', async () => {
		const { container } = await all();
		// Student 15, Dadda 17, Parhami 15,5, Wallace 14,5.
		expect(bold(container, 'Área (A_FA)')).toEqual([false, false, false, true]);
		expect(bold(container, 'Atraso (T_FA)')).toEqual([true, false, false, true]);
		expect(bold(container, 'Níveis antes do CPA')).toEqual([true, false, false, false]);
		expect(bold(container, 'Área × atraso')).toEqual([false, false, false, true]);
		// Not a cost: the number of cells of a kind is not better smaller by itself.
		expect(bold(container, 'HA')).toEqual([false, false, false, false]);
		// Among the circuits shown: without Wallace, the student has the smallest area.
		await page.getByLabelText('Wallace').click();
		await expect.poll(() => bold(container, 'Área (A_FA)')).toEqual([true, false, false]);
		await expect.element(page.getByText(/^Em negrito, o menor valor/)).toBeVisible();
	});

	it('shows, when asked, how much each solution differs from the student', async () => {
		const { container } = await all();
		expect(row(container, 'Área (A_FA)')).toEqual(['Área (A_FA)', '15', '17', '15,5', '14,5']);
		await page.getByLabelText('Mostrar a diferença para o seu circuito').click();
		await expect
			.poll(() => row(container, 'Área (A_FA)'))
			.toEqual(['Área (A_FA)', '15', '17 (+2)', '15,5 (+0,5)', '14,5 (−0,5)']);
		expect(row(container, 'Atraso (T_FA)')).toEqual([
			'Atraso (T_FA)',
			'6',
			'7 (+1)',
			'7 (+1)',
			'6 (=)'
		]);
		expect(row(container, 'HA')).toEqual(['HA', '4', '8 (+4)', '5 (+1)', '3 (−1)']);
		// Yes or no has no difference.
		expect(row(container, 'Não dominada')).toEqual(['Não dominada', 'não', 'não', 'não', 'sim']);
	});

	it('an incomplete circuit has no difference to show yet, and says so', async () => {
		const session = r2Levels(core, 2);
		session.solution(false, 'wallace').free();
		const { container } = await show(session);
		await page.getByLabelText('Mostrar a diferença para o seu circuito').click();
		await expect
			.element(page.getByText('A diferença aparece quando o seu circuito estiver completo.'))
			.toBeVisible();
		expect(row(container, 'Área (A_FA)')?.[2]).toBe('14,5');
		// Nor is an incomplete circuit the smallest of anything.
		expect(bold(container, 'Área (A_FA)')).toEqual([false, false]);
	});
});
