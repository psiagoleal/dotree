// Caminho relativo: app/web/videos/legenda.ts
// MT-48: what the videos add on top of the app, and only in them: a caption bar, a title
// card, a visible mouse pointer and a highlight on what a caption talks about. All of it
// ignores the mouse (pointer-events: none) and is hidden from assistive technology, so the
// scenes use the same locators as the e2e suite.
import type { Locator, Page } from '@playwright/test';

/** Milliseconds a caption stays on screen per character, with a floor. */
const LEITURA = Number(process.env.VIDEO_LEITURA ?? 55);
const MINIMO = 2200;

/** Installs the pointer before any page script runs; survives navigations and reloads. */
export async function preparar(page: Page) {
	await page.addInitScript(() => {
		const instalar = () => {
			if (document.getElementById('video-cursor')) return;
			const c = document.createElement('div');
			c.id = 'video-cursor';
			c.setAttribute('aria-hidden', 'true');
			Object.assign(c.style, {
				position: 'fixed',
				left: '-40px',
				top: '-40px',
				width: '18px',
				height: '18px',
				margin: '-9px 0 0 -9px',
				borderRadius: '50%',
				background: 'rgba(220, 38, 38, 0.55)',
				border: '2px solid #fff',
				boxShadow: '0 0 0 1px rgba(0,0,0,.45)',
				zIndex: '2147483647',
				pointerEvents: 'none',
				transition: 'left .12s linear, top .12s linear, transform .12s'
			});
			document.documentElement.appendChild(c);
			addEventListener(
				'mousemove',
				(e) => {
					c.style.left = `${e.clientX}px`;
					c.style.top = `${e.clientY}px`;
				},
				true
			);
			addEventListener('mousedown', () => (c.style.transform = 'scale(1.7)'), true);
			addEventListener('mouseup', () => (c.style.transform = ''), true);
		};
		if (document.documentElement) instalar();
		else addEventListener('DOMContentLoaded', instalar);
	});
}

async function mostrar(page: Page, texto: string, titulo: boolean) {
	await page.evaluate(
		([texto, titulo]) => {
			let el = document.getElementById('video-legenda');
			if (!el) {
				el = document.createElement('div');
				el.id = 'video-legenda';
				el.setAttribute('aria-hidden', 'true');
				document.documentElement.appendChild(el);
			}
			const base = {
				position: 'fixed',
				zIndex: '2147483646',
				pointerEvents: 'none',
				color: '#fff',
				fontFamily: 'system-ui, sans-serif',
				textAlign: 'center',
				boxSizing: 'border-box'
			};
			const estilo = titulo
				? {
						...base,
						inset: '0',
						display: 'flex',
						flexDirection: 'column',
						justifyContent: 'center',
						alignItems: 'center',
						background: 'rgba(15, 23, 42, 0.94)',
						fontSize: '44px',
						fontWeight: '600',
						lineHeight: '1.3',
						padding: '0 10%',
						bottom: '',
						left: '',
						transform: '',
						maxWidth: '',
						borderRadius: '0'
					}
				: {
						...base,
						inset: '',
						display: 'block',
						bottom: '22px',
						left: '50%',
						transform: 'translateX(-50%)',
						maxWidth: '88%',
						background: 'rgba(15, 23, 42, 0.86)',
						fontSize: '24px',
						fontWeight: '500',
						lineHeight: '1.35',
						padding: '10px 22px',
						borderRadius: '10px'
					};
			Object.assign(el.style, estilo);
			el.innerText = texto;
		},
		[texto, titulo] as const
	);
}

/** A caption at the bottom of the screen, kept long enough to be read. */
export async function legenda(page: Page, texto: string, ms?: number) {
	await mostrar(page, texto, false);
	await page.waitForTimeout(ms ?? Math.max(MINIMO, texto.length * LEITURA));
}

/** Removes the caption, so the next part of the screen is seen whole. */
export async function semLegenda(page: Page) {
	await page.evaluate(() => document.getElementById('video-legenda')?.remove());
}

/** A full-screen title card, for the start of a scene. */
export async function titulo(page: Page, texto: string, ms = 2600) {
	await mostrar(page, texto, true);
	await page.waitForTimeout(ms);
	await semLegenda(page);
}

/** Scrolls to a region, outlines it and keeps it on screen with a caption. */
export async function destacar(alvo: Locator, texto: string, ms?: number) {
	await alvo.scrollIntoViewIfNeeded();
	await alvo.evaluate((el: HTMLElement) => {
		el.dataset.videoOutline = el.style.outline;
		el.style.outline = '4px solid rgba(220, 38, 38, 0.85)';
		el.style.outlineOffset = '4px';
	});
	await legenda(alvo.page(), texto, ms);
	await alvo
		.evaluate((el: HTMLElement) => {
			el.style.outline = el.dataset.videoOutline ?? '';
			el.style.outlineOffset = '';
		})
		.catch(() => {});
}

/** Types like a person, so the viewer sees the text appear. */
export async function digitar(campo: Locator, texto: string) {
	await campo.click();
	await campo.fill('');
	await campo.pressSequentially(texto, { delay: 70 });
}
