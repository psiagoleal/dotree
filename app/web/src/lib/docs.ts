// Caminho relativo: app/web/src/lib/docs.ts
// MT-56: the documentation the interface links to, on the repository's main branch. The
// pages are in Portuguese; the anchors are the ones GitHub gives the headings.
import type { CostProfile } from '#lib/core.ts';

const BASE = 'https://github.com/psiagoleal/dotree/blob/main/';
const STUDY = `${BASE}docs/estudos/contadores-por-tecnologia/README.md`;

export const DOCS = {
	/** Spec 00: the cost convention, A_FA and T_FA, the default. */
	costConvention: `${BASE}docs/specs/00-transversal.md#convenção-de-custo`,
	/** The study of the measured sets: method, tables, proofs. */
	study: STUDY,
	/** The sets and the architecture of the 7:3 each one gives the VHDL. */
	studySets: `${STUDY}#conjuntos-do-dotree`,
	/** Spec 06: the files of the VHDL. */
	vhdl: `${BASE}docs/specs/06-vhdl.md#arquivos-gerados`,
	/** ADR 0005: the counters and their FA networks. */
	counters: `${BASE}docs/adr/0005-modelo-de-celula-composta.md`,
	/** Spec 03: the optimizer (AJU-14) and the preferred compression (AJU-15). */
	optimizer: `${BASE}docs/specs/03-ajuda-sob-demanda.md`
} as const;

/** The section of one measured set in the study (headings named after the set). */
export function studySet(p: CostProfile): string {
	return `${STUDY}#${p.toLowerCase()}`;
}
