// Caminho relativo: app/web/src/lib/components/VhdlView.svelte.spec.ts
// VHDL panel (spec 06) against the real core.
import { beforeAll, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import VhdlView from './VhdlView.svelte';
import { loadCore, type Core } from '#lib/core.ts';
import { formOn, r2, r2Levels } from '#lib/testing/r2.ts';
import { MEASURED_COSTS } from '#lib/costs.ts';
import { DOCS } from '#lib/docs.ts';

let core: Core;

beforeAll(async () => {
	core = await loadCore();
});

const zipButton = () => page.getByRole('button', { name: 'Baixar todos (.zip)' });
const nameInput = () => page.getByRole('textbox', { name: 'Nome da entidade' });
const fileNames = (c: HTMLElement) =>
	[...c.querySelectorAll('pre[data-file]')].map((p) => p.getAttribute('data-file'));

describe('VhdlView (VHD-05, VHD-07, VHD-08)', () => {
	it('is disabled while the circuit is incomplete, saying why (VHD-07)', async () => {
		const s = r2Levels(core, 3);
		const { container } = await render(VhdlView, { session: s, snap: s.snapshot() });
		await expect.element(zipButton()).toBeDisabled();
		await expect.element(page.getByText('O VHDL exige o circuito completo.')).toBeVisible();
		expect(fileNames(container)).toEqual([]);
	});

	it('lists the files of R2 under the chosen name', async () => {
		const s = r2(core);
		const { container } = await render(VhdlView, { session: s, snap: s.snapshot() });
		expect(fileNames(container)).toEqual([
			'full_adder.vhd',
			'half_adder.vhd',
			'dotree_circuito.vhd',
			'dotree_circuito_comportamental.vhd',
			'tb_dotree_circuito.vhd',
			'dotree_circuito_de2.vhd',
			'tb_dotree_circuito_de2.vhd',
			'dotree_circuito.qpf',
			'dotree_circuito.qsf'
		]);
		await expect
			.element(page.getByText(/^Inclui o topo para a placa DE2 \(dotree_circuito_de2\.vhd\)/))
			.toBeVisible();
		await nameInput().fill('meu_somador');
		await expect
			.element(page.getByRole('button', { name: 'Copiar meu_somador.vhd' }))
			.toBeVisible();
		expect(container.querySelector('pre[data-file="meu_somador.vhd"]')?.textContent).toContain(
			'entity meu_somador is'
		);
		await expect.element(zipButton()).toBeEnabled();
	});

	it('refuses a name the circuit already uses (VHD-08)', async () => {
		const s = r2(core);
		const { container } = await render(VhdlView, { session: s, snap: s.snapshot() });
		await nameInput().fill('FA1');
		await expect.element(nameInput()).toHaveAttribute('aria-invalid', 'true');
		await expect.element(page.getByText(/^Nome inválido/)).toBeVisible();
		await expect.element(zipButton()).toBeDisabled();
		expect(fileNames(container)).toEqual([]);
	});

	it('copies a file and says so (VHD-05)', async () => {
		const writeText = vi.fn(() => Promise.resolve());
		vi.spyOn(navigator, 'clipboard', 'get').mockReturnValue({ writeText } as unknown as Clipboard);
		const s = r2(core);
		const { container } = await render(VhdlView, { session: s, snap: s.snapshot() });
		await page.getByRole('button', { name: 'Copiar full_adder.vhd' }).click();
		expect(writeText).toHaveBeenCalledWith(
			container.querySelector('pre[data-file="full_adder.vhd"]')?.textContent
		);
		await expect.element(page.getByRole('status')).toHaveTextContent('full_adder.vhd copiado.');
		vi.restoreAllMocks();
	});

	it('says why a circuit beyond the board gets no DE2 files (PLA-01)', async () => {
		// One dot per column: complete from the start, 19 input bits.
		const s = core.openSession('A + 1024B', { A: 10, B: 9 });
		const { container } = await render(VhdlView, { session: s, snap: s.snapshot() });
		await expect
			.element(
				page.getByText(
					'Sem topo para a placa DE2: ela tem 18 chaves, e este circuito tem 19 bits de entrada.'
				)
			)
			.toBeVisible();
		expect(fileNames(container)).not.toContain('dotree_circuito.qsf');
	});
	it('MT-56 (VHD-12): says which 7:3 comes out and why, and links to the documentation', async () => {
		const seven = 'ABCDEFG'.split('');
		const s = core.openSession(seven.join('+'), Object.fromEntries(seven.map((v) => [v, 1])));
		formOn(
			s,
			0,
			seven.map((v) => `${v.toLowerCase()}0`)
		);
		s.concludeLevel();
		const { container, rerender } = await render(VhdlView, { session: s, snap: s.snapshot() });
		const arch = page.getByTestId('vhdl-arch');
		await expect.element(arch).toHaveTextContent(/O counter_7_3 é a rede de 4 FA/);
		await expect
			.element(page.getByRole('link', { name: 'Sobre os arquivos gerados (spec 06)' }))
			.toHaveAttribute('href', DOCS.vhdl);

		expect(s.setCosts(MEASURED_COSTS.asicSky130)).toBe(true);
		await rerender({ session: s, snap: s.snapshot() });
		await expect
			.element(arch)
			.toHaveTextContent(
				/O counter_7_3 sai por código termômetro, sem FA, a arquitetura medida para os custos ASIC sky130, rápido/
			);
		await expect
			.element(page.getByRole('link', { name: 'Arquitetura de cada conjunto de custos' }))
			.toHaveAttribute('href', DOCS.studySets);
		const counter = container.querySelector('pre[data-file="counter_7_3.vhd"]')!.textContent!;
		expect(counter).toContain('architecture termometro of counter_7_3 is');

		expect(s.setCosts(MEASURED_COSTS.fpgaLut4)).toBe(true);
		await rerender({ session: s, snap: s.snapshot() });
		await expect.element(arch).toHaveTextContent(/descrito só pela função/);
		expect(container.querySelector('pre[data-file="counter_7_3.vhd"]')!.textContent).toContain(
			'architecture funcional of counter_7_3 is'
		);
		// MT-57: the DE2 in Quartus, the same function, and the metrics in LE and ns.
		expect(s.setCosts(MEASURED_COSTS.quartusDe2)).toBe(true);
		await rerender({ session: s, snap: s.snapshot() });
		await expect
			.element(arch)
			.toHaveTextContent(
				/descrito só pela função, a arquitetura medida para os custos Quartus, DE2/
			);
		const top = container.querySelector('pre[data-file="dotree_circuito.vhd"]')!.textContent!;
		expect(top).toContain('area 8 LE; atraso 2,78 ns');
	});

	it('MT-56: no 7:3, no note on its architecture', async () => {
		const s = r2(core);
		await render(VhdlView, { session: s, snap: s.snapshot() });
		await expect.element(page.getByTestId('vhdl-arch')).not.toBeInTheDocument();
	});
});
