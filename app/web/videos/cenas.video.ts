// Caminho relativo: app/web/videos/cenas.video.ts
// MT-48: one video per feature, and the complete one with every scene in order. Each video
// is copied to videos/saida/<id>.webm once its page closes.
import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { test } from '@playwright/test';
import { preparar, titulo } from './legenda';
import { abrir, CENAS } from './roteiro';

const SAIDA = fileURLToPath(new URL('./saida', import.meta.url));
mkdirSync(SAIDA, { recursive: true });

const SO = process.env.SO?.split(/[\s,]+/).filter(Boolean);
const escolhidas = SO ? CENAS.filter((c) => SO.some((s) => c.id.startsWith(s))) : CENAS;

test.describe.configure({ mode: 'parallel' });

async function gravar(page: import('@playwright/test').Page, id: string) {
	const video = page.video();
	await page.close();
	await video?.saveAs(`${SAIDA}/${id}.webm`);
}

for (const cena of escolhidas) {
	test(cena.id, async ({ page }, info) => {
		await preparar(page);
		await abrir(page, cena);
		await cena.rodar(page, info.outputDir);
		await page.waitForTimeout(1200);
		await gravar(page, cena.id);
	});
}

if (!SO || SO.includes('00')) {
	test('00-completo', async ({ page }, info) => {
		test.setTimeout(60 * 60_000);
		await preparar(page);
		await page.goto('./');
		await titulo(page, 'dotree: árvores de redução de pontos, passo a passo', 3500);
		for (const cena of CENAS) {
			await abrir(page, cena);
			await cena.rodar(page, info.outputDir);
		}
		await page.waitForTimeout(1500);
		await gravar(page, '00-completo');
	});
}
