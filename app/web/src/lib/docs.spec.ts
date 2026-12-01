// Caminho relativo: app/web/src/lib/docs.spec.ts
// MT-56: the links point to files and headings that exist in the repository.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DOCS, studySet } from './docs';
import { MEASURED_KEYS } from './costs';

const ROOT = new URL('../../../../', import.meta.url);

/** The anchor GitHub gives a heading: lower case, spaces to dashes, punctuation dropped. */
function anchor(heading: string): string {
	return heading
		.toLowerCase()
		.replace(/[^\p{L}\p{N} -]/gu, '')
		.replace(/ /g, '-');
}

function check(url: string) {
	const m = url.match(/^https:\/\/github\.com\/psiagoleal\/dotree\/blob\/main\/([^#]+)(?:#(.+))?$/);
	expect(m, url).not.toBeNull();
	const text = readFileSync(new URL(m![1], ROOT), 'utf-8');
	if (m![2]) {
		const anchors = [...text.matchAll(/^#+ (.+)$/gm)].map((h) => anchor(h[1]));
		expect(anchors, url).toContain(m![2]);
	}
}

describe('DOCS (MT-56)', () => {
	it('every link is a file of the repository, and every anchor a heading of it', () => {
		for (const url of Object.values(DOCS)) check(url);
		for (const p of MEASURED_KEYS) check(studySet(p));
	});
});
