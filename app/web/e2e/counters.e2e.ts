// Caminho relativo: app/web/e2e/counters.e2e.ts
// MT-32b (CMP-20, ADR 0005): a 7:3 counter through the interface, by keyboard, up to the
// verification and the VHDL; and the accessibility audit with a counter on the screen.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { point } from './r2';

test.use({ locale: 'pt-BR' });

const SEVEN = ['A', 'B', 'C', 'D', 'E', 'F', 'G'];

/** A + B + … + G, one bit each: seven points in 2^0, W = 3. */
async function seven(page: Page) {
	await page.goto('./');
	await page.getByLabel('Expressão').fill(SEVEN.join(' + '));
	for (const v of SEVEN) await page.locator(`input[name="width-${v}"]`).fill('1');
	await page.getByRole('button', { name: 'Montar a matriz' }).click();
}

/** Space selects the focused point and F forms the cell (spec 02, keyboard). */
async function sevenByKeyboard(page: Page) {
	for (const v of SEVEN) {
		await point(page, 0, `${v.toLowerCase()}0`).focus();
		await page.keyboard.press('Space');
	}
	await expect(page.getByText('Seleção: 7')).toBeVisible();
	await page.keyboard.press('f');
}

test('a 7:3 counter by keyboard: one cell adds seven bits, verified and in the VHDL (CMP-20, VHD-11)', async ({
	page
}) => {
	await seven(page);
	// Six points are refused with the rule, which names the counters.
	for (const v of SEVEN.slice(0, 6)) await point(page, 0, `${v.toLowerCase()}0`).click();
	await page.getByRole('button', { name: 'Formar célula' }).click();
	await expect(page.getByRole('alert')).toHaveText(
		'Um FA usa 3 pontos; um HA, 2; um contador 7:3, 7; um contador 15:4, 15; e um contador 31:5, 31. A seleção tem 6.'
	);
	await page.getByRole('button', { name: 'Limpar seleção' }).click();

	await sevenByKeyboard(page);
	await expect(page.getByTestId('metrics')).toContainText(/7:3\s*1/);
	await page.getByRole('button', { name: 'Concluir nível' }).click();
	await expect(page.getByTestId('complete')).toBeVisible();
	await expect(page.getByTestId('metrics')).toContainText(/Área\s*4\s/);
	await expect(page.getByTestId('metrics')).toContainText(/Atraso\s*3\s/);

	await expect(page.locator('svg [data-cell="1"] title')).toHaveText('C73_1');
	await expect(page.getByTestId('wiring-table').getByRole('row', { name: /C73_1/ })).toContainText(
		'a0, b0, c0, d0, e0, f0, g0'
	);

	// The comparison gets the counter rows: the student used one, Dadda none.
	await page.getByRole('button', { name: 'Solução de Dadda', exact: true }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'Mostrar', exact: true }).click();
	const row = page.getByTestId('comparison-table').getByRole('row', { name: /^7:3/ });
	await expect(row.getByRole('cell')).toHaveText(['1', '0']);
	await expect(
		page.getByTestId('comparison-table').getByRole('row', { name: /^15:4/ })
	).toBeVisible();

	await page.getByRole('button', { name: 'Verificar circuito' }).click();
	await expect(page.getByTestId('verify-result')).toHaveText('128 casos, exaustivo, 0 erros.');
	await expect(page.locator('pre[data-file="counter_7_3.vhd"]')).toContainText(
		'entity counter_7_3 is'
	);
	await expect(page.locator('pre[data-file="dotree_circuito.vhd"]')).toContainText(
		'C73_1 : counter_7_3 port map'
	);
});

for (const scheme of ['light', 'dark'] as const) {
	test(`no serious or critical accessibility violation with a counter, ${scheme} theme (GER-07)`, async ({
		page
	}) => {
		await page.emulateMedia({ colorScheme: scheme });
		await seven(page);
		await sevenByKeyboard(page);
		await page.getByRole('button', { name: 'Concluir nível' }).click();
		await page.getByTestId('costs-summary').click();
		const { violations } = await new AxeBuilder({ page }).analyze();
		const serious = violations
			.filter((v) => v.impact === 'serious' || v.impact === 'critical')
			.map((v) => `${v.id} (${v.impact}) ${v.nodes.map((n) => n.target.join(' ')).join(' | ')}`);
		expect(serious).toEqual([]);
	});
}

test('a 31:5 counter: one cell counts 31 bits, verified, drawn and in the VHDL (MT-52)', async ({
	page
}) => {
	const vars = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H'];
	await page.setViewportSize({ width: 1280, height: 900 });
	await page.goto('./');
	await page
		.getByLabel('Expressão')
		.fill(
			'A+B+C+D+E+F+G+H + AB+AC+AD+AE+AF+AG+AH + BC+BD+BE+BF+BG+BH + CD+CE+CF+CG+CH + DE+DF+DG+DH + EF'
		);
	for (const v of vars) await page.locator(`input[name="width-${v}"]`).fill('1');
	await page.getByRole('button', { name: 'Montar a matriz' }).click();
	const column = page
		.getByTestId('level-current')
		.getByRole('group', { name: /2\^0,/ })
		.getByRole('button');
	await expect(column).toHaveCount(31);
	for (const dot of await column.all()) await dot.click();
	await expect(page.getByText('Seleção: 31')).toBeVisible();
	await page.getByRole('button', { name: 'Formar célula' }).click();
	await page.getByRole('button', { name: 'Concluir nível' }).click();
	await expect(page.getByTestId('complete')).toBeVisible();
	await expect(page.getByTestId('metrics')).toContainText(/31:5\s*1/);
	await expect(page.getByTestId('metrics')).toContainText(/Área\s*26\s/);
	await expect(page.getByTestId('metrics')).toContainText(/Atraso\s*9\s/);
	await expect(page.locator('svg [data-cell="1"] title')).toHaveText('C315_1');

	await page.getByRole('button', { name: 'Verificar circuito' }).click();
	await expect(page.getByTestId('verify-result')).toHaveText('256 casos, exaustivo, 0 erros.');
	await expect(page.locator('pre[data-file="counter_31_5.vhd"]')).toContainText(
		'entity counter_31_5 is'
	);
	await expect(page.locator('pre[data-file="dotree_circuito.vhd"]')).toContainText(
		'C315_1 : counter_31_5 port map'
	);
});

test('MT-56 (VHD-12): the ASIC set gives the thermometer 7:3, says where it came from and survives a reload', async ({
	page
}) => {
	await seven(page);
	await sevenByKeyboard(page);
	await page.getByRole('button', { name: 'Concluir nível' }).click();
	await expect(page.getByTestId('complete')).toBeVisible();
	await expect(page.locator('pre[data-file="counter_7_3.vhd"]')).toContainText(
		'architecture structural of counter_7_3 is'
	);

	await page.getByTestId('costs-summary').click();
	await page.getByRole('button', { name: 'ASIC sky130, rápido' }).click();
	await expect(page.getByTestId('costs-badge')).toHaveText('medidos: ASIC sky130, rápido');
	await expect(page.getByTestId('metrics')).toContainText(/Atraso\s*1,69/);
	await expect(page.getByTestId('vhdl-arch')).toContainText(
		'O counter_7_3 sai por código termômetro, sem FA'
	);
	await expect(page.locator('pre[data-file="counter_7_3.vhd"]')).toContainText(
		'architecture termometro of counter_7_3 is'
	);
	await expect(page.locator('pre[data-file="dotree_circuito.vhd"]')).toContainText(
		'-- Custos: ASIC sky130, rapido, medidos por sintese (https://github.com/psiagoleal/dotree/blob/main/docs/estudos/contadores-por-tecnologia/README.md)'
	);

	// The set is in the saved exercise, with its VHDL.
	await page.reload();
	await page.getByRole('button', { name: 'Retomar' }).click();
	await expect(page.getByTestId('costs-badge')).toHaveText('medidos: ASIC sky130, rápido');
	await expect(page.locator('pre[data-file="counter_7_3.vhd"]')).toContainText(
		'architecture termometro of counter_7_3 is'
	);
});

test('MT-57 and MT-58: the DE2 set in LE and ns, in the metrics, the VHDL and after a reload; then own costs in gates', async ({
	page
}) => {
	await seven(page);
	await sevenByKeyboard(page);
	await page.getByRole('button', { name: 'Concluir nível' }).click();
	await expect(page.getByTestId('complete')).toBeVisible();

	await page.getByTestId('costs-summary').click();
	await page.getByRole('button', { name: 'Quartus, DE2' }).click();
	await expect(page.getByTestId('costs-badge')).toHaveText('medidos: Quartus, DE2');
	await expect(page.getByTestId('metrics')).toContainText(/Área\s*8\s*LE/);
	await expect(page.getByTestId('metrics')).toContainText(/Atraso\s*2,78\s*ns/);
	await expect(page.getByTestId('costs-origin')).toContainText(
		'Origem: medidos no Quartus II 13.0 para a DE2'
	);
	await expect(page.locator('pre[data-file="counter_7_3.vhd"]')).toContainText(
		'architecture funcional of counter_7_3 is'
	);
	await expect(page.locator('pre[data-file="dotree_circuito.vhd"]')).toContainText(
		'area 8 LE; atraso 2,78 ns'
	);

	await page.reload();
	await page.getByRole('button', { name: 'Retomar' }).click();
	await expect(page.getByTestId('costs-badge')).toHaveText('medidos: Quartus, DE2');
	await expect(page.getByTestId('metrics')).toContainText(/Área\s*8\s*LE/);

	// Own costs in gates and ns: a 7:3 of 20 gates and 1,2 ns.
	await page.getByTestId('costs-summary').click();
	await page.getByRole('combobox', { name: 'Unidades' }).selectOption('gatesNs');
	await page.getByRole('textbox', { name: 'Área do 7:3', exact: true }).fill('20');
	await page.getByRole('textbox', { name: 'Atraso do 7:3', exact: true }).fill('1,2');
	await page.getByRole('button', { name: 'Aplicar custos' }).click();
	await expect(page.getByTestId('metrics')).toContainText(/Área\s*20\s*portas/);
	await expect(page.getByTestId('metrics')).toContainText(/Atraso\s*1,2\s*ns/);
	await expect(page.getByTestId('costs-badge')).toHaveCount(0);
	await expect(page.getByTestId('costs')).toContainText('alterados');
	await expect(page.locator('pre[data-file="counter_7_3.vhd"]')).toContainText(
		'architecture structural of counter_7_3 is'
	);
});
