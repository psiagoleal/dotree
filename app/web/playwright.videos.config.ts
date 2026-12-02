// Caminho relativo: app/web/playwright.videos.config.ts
// MT-48: the feature videos. Same production build and static server as the e2e suite,
// but each scene is recorded at 1280 x 720, slowed down so a person can follow it, and
// saved under videos/saida (see videos/gerar.sh). `pnpm run build` with BASE_PATH=/dotree
// must have been run first.
import { defineConfig, devices } from '@playwright/test';

const base = process.env.BASE_PATH ?? '/dotree';
const port = Number(process.env.E2E_PORT ?? 4181);
const size = { width: 1280, height: 720 };

export default defineConfig({
	testDir: 'videos',
	testMatch: '**/*.video.ts',
	outputDir: 'videos/test-results',
	timeout: 10 * 60_000,
	workers: Number(process.env.VIDEO_WORKERS ?? 3),
	reporter: 'list',
	expect: { timeout: 15_000 },
	use: {
		actionTimeout: 20_000,
		...devices['Desktop Chrome'],
		baseURL: `http://localhost:${port}${base}/`,
		locale: 'pt-BR',
		viewport: size,
		deviceScaleFactor: 1,
		video: { mode: 'on', size },
		launchOptions: { slowMo: Number(process.env.VIDEO_SLOWMO ?? 120) }
	},
	webServer: {
		command: `node e2e/serve.mjs build ${port} ${base}`,
		port,
		reuseExistingServer: true
	}
});
