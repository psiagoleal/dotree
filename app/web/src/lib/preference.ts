// Caminho relativo: app/web/src/lib/preference.ts
// MT-50: the preferred compression of the optimizer (AJU-15). The choice is the page's, not
// the exercise's: it only picks which preferred circuit is shown next to the options.
import type { CompressionSession, Optimizer, Preference } from '#lib/core.ts';
import { m } from '#lib/paraglide/messages.js';

/** 'auto' shows only the optimizer's options; a preference adds its circuit. */
export type PreferenceChoice = Preference | 'auto';

export const CHOICES: PreferenceChoice[] = ['auto', 'faHa', 'upTo73', 'upTo154', 'upTo315'];

/** The choice in the selector. */
export function choiceLabel(c: PreferenceChoice): string {
	switch (c) {
		case 'auto':
			return m.optimizer_preference_auto();
		case 'faHa':
			return m.optimizer_preference_faHa();
		case 'upTo73':
			return m.optimizer_preference_upTo73();
		case 'upTo154':
			return m.optimizer_preference_upTo154();
		case 'upTo315':
			return m.optimizer_preference_upTo315();
	}
}

/** The preference inside a sentence: "FA e HA", "até o 7:3". */
export function preferenceName(p: Preference): string {
	switch (p) {
		case 'faHa':
			return m.optimizer_preference_name_faHa();
		case 'upTo73':
			return m.optimizer_preference_name_upTo73();
		case 'upTo154':
			return m.optimizer_preference_name_upTo154();
		case 'upTo315':
			return m.optimizer_preference_name_upTo315();
	}
}

/** The chosen preference's circuit: its index among the optimizer's options and whether an
 *  option dominates it; null for 'auto', before step 1 (`o` null) or without a circuit. */
export function chosen(
	session: CompressionSession,
	o: Optimizer | null,
	c: PreferenceChoice
): { preference: Preference; index: number; dominated: boolean } | null {
	if (!o || c === 'auto' || !o.preferred.includes(c)) return null;
	const p = session.optimizerPreferred(c);
	return p ? { preference: c, ...p } : null;
}
