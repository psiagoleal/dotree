// Caminho relativo: app/web/src/lib/core.ts
// Loads the dotree-core WebAssembly module and types what it returns. The interface never
// reimplements domain rules (ADR 0001); it only calls into this module.
import init, {
	buildMatrix as wasmBuildMatrix,
	coreVersion,
	Session,
	SolutionMethod
} from '#lib/wasm/dotree.js';

export interface Term {
	/** Decimal string: coefficients can exceed a JS number. */
	coefficient: string;
	vars: string;
	/** Value of the term with every input at its maximum (decimal string). */
	max: string;
}

/** A variable in use, with its width and largest value `2^width - 1`. */
export interface Input {
	var: string;
	width: number;
	max: string;
}

export interface Factor {
	var: string;
	bit: number;
}

export interface Dot {
	id: number;
	column: number;
	/** Index into `Matrix.terms`, which picks the color (COR-01). */
	term: number;
	/** Identifier shared by every artifact: `a1_b0`, `e0`. */
	signal: string;
	factors: Factor[];
}

export interface Matrix {
	terms: Term[];
	inputs: Input[];
	dots: Dot[];
	heights: number[];
	outputWidth: number;
	vMax: string;
	andGates: number;
	warnings: CoreWarning[];
	/** Heights of a height profile (EXP-16), column 0 first; null for an expression. */
	profile: { input: number[]; output: number[] } | null;
}

export type CoreWarning = { code: 'unusedWidth'; var: string };

export type CoreError =
	| {
			code: 'syntax';
			kind:
				| 'empty'
				| 'unexpectedChar'
				| 'lowercaseVariable'
				| 'unexpectedToken'
				| 'unexpectedEnd'
				| 'zeroCoefficient'
				| 'numberTooLarge';
			char: string | null;
			column: number;
			expected: ('operand' | 'operator' | 'closeParen' | 'end')[];
	  }
	| { code: 'missingWidth'; var: string }
	| { code: 'widthOutOfRange'; var: string; width: number; min: number; max: number }
	| { code: 'repeatedVariable'; var: string }
	| { code: 'noVariables' }
	| { code: 'coefficientTooLarge' }
	| { code: 'tooManyInputBits'; total: number; limit: number }
	| { code: 'tooManyDots'; count: number; limit: number }
	| { code: 'badWidths' }
	| { code: 'profile'; kind: 'syntax'; column: number }
	| { code: 'profile'; kind: 'noDots' }
	| { code: 'profile'; kind: 'tooManyDots'; dots: number; limit: number }
	| { code: 'profile'; kind: 'tooManyColumns'; limit: number }
	| { code: 'profile'; kind: 'outputTooSmall' | 'emptyColumn'; column: number };

export type BuildResult = { ok: true; matrix: Matrix } | { ok: false; error: CoreError };

// ---------------------------------------------------------------- compression (MT-12a)
// Times (`ready`, `delay`) and `area` are in hundredths of T_FA and A_FA, under the
// session's costs (GER-12): by default FA = 100 and HA = 50.

/** Area and delay of each cell, in hundredths of A_FA and T_FA (GER-12). A counter without
 *  a cost of its own costs its FA network: 7:3 is 4 FA, 3 deep; 15:4 is 11 FA, 5 deep;
 *  31:5 is 26 FA, 9 deep (ADR 0005). */
export interface Costs {
	faArea: number;
	faDelay: number;
	haArea: number;
	haDelay: number;
	c73Area?: number;
	c73Delay?: number;
	c154Area?: number;
	c154Delay?: number;
	c315Area?: number;
	c315Delay?: number;
	/** MT-56: the measured set these costs are; the core refuses it when a value differs. */
	profile?: CostProfile;
	/** MT-58: absolute units; without them, hundredths of A_FA and T_FA. */
	units?: CostUnits;
}

/** MT-58: logic gates or logic elements (LE) for the area, nanoseconds for the delay. */
export type CostUnits = 'gatesNs' | 'leNs';
export const COST_UNITS: CostUnits[] = ['gatesNs', 'leNs'];

/** The measured cost sets (ADR 0006), by their name in the file. */
export type CostProfile = 'asicSky130' | 'fpgaLut6' | 'fpgaLut4' | 'quartusDe2';

/** The convention of spec 00: FA 1 A_FA and 1 T_FA, HA 0.5 and 0.5. */
export const DEFAULT_COSTS: Costs = { faArea: 100, faDelay: 100, haArea: 50, haDelay: 50 };
/** Each cost goes from 0.01 to 100, in hundredths. */
export const COST_MIN = 1;
export const COST_MAX = 10_000;
/** MT-58: the greatest cost in absolute units, as the core's `Costs::MAX_ABSOLUTE`. */
export const COST_MAX_ABSOLUTE = 1_000_000;

/** FA, HA and the one-column counters 7:3, 15:4 and 31:5 (ADR 0005, CMP-20). */
export type CellKind = 'fa' | 'ha' | 'c73' | 'c154' | 'c315';

export interface LevelPoint {
	id: number;
	column: number;
	ready: number;
	signal: string;
	/** `upper` is bit 2 or 3 of a counter (`k<n>_2`, `k<n>_3`). */
	origin: 'input' | 'sum' | 'carry' | 'upper';
	/** Term of an input point (its colour); null for cell outputs. */
	term: number | null;
}

export interface PendingCell {
	kind: CellKind;
	column: number;
	/** Point ids, in canonical order. */
	inputs: number[];
	ready: number;
}

export interface Cell extends PendingCell {
	number: number;
	sum: number;
	/** Null when the carry fell beyond the output and was dropped (CMP-09). */
	carry: number | null;
	/** Bits 2 and up of a counter, those below W; empty for FA and HA. */
	upper: number[];
}

export interface Level {
	points: LevelPoint[];
	cells: Cell[];
	cpa: boolean;
}

export interface Snapshot {
	/** Index of the current level (0 = the initial matrix). */
	level: number;
	/** Concluded levels, oldest first. */
	levels: Level[];
	current: { points: LevelPoint[]; pending: PendingCell[] };
	heights: number[];
	metrics: {
		fa: number;
		ha: number;
		c73: number;
		c154: number;
		c315: number;
		andGates: number;
		area: number;
		delay: number;
	};
	/** The costs the metrics and readiness were computed with (GER-12). */
	costs: Costs;
	canUndo: boolean;
	canRedo: boolean;
	/** Why "close with CPA" is disabled, or null when it is available (CMP-10). */
	cpa: CpaBlock | null;
	/** Once complete: the point carrying each bit R_0..R_{W-1}, null for a constant 0 (CMP-12). */
	result: (number | null)[] | null;
	/** Cells on a path of maximum delay: numbers, and indices into `current.pending` (CMP-15). */
	critical: { cells: number[]; pending: number[] };
	/** The output profile, column 0 first, and whether it was reached (CMP-19); null for an
	 *  expression. */
	profile: { output: number[]; reached: boolean } | null;
}

export type CpaBlock =
	| { code: 'columnTooTall'; column: number; height: number }
	| { code: 'threeNotFirst'; column: number }
	| { code: 'nothingToAdd' }
	| { code: 'pendingCells' };

export type Rejection =
	| { code: 'mixedColumns' }
	| { code: 'wrongCount'; count: number }
	| { code: 'alreadyInCell'; point: number }
	| { code: 'notInCurrentLevel'; point: number }
	| { code: 'duplicateSelection'; point: number }
	| { code: 'emptyLevel' }
	| { code: 'cpaUnavailable'; block: CpaBlock }
	| { code: 'noSuchLevel'; level: number }
	| { code: 'badSelection' };

export type ActionResult = { ok: true; kind?: CellKind } | { ok: false; rejection: Rejection };

// ---------------------------------------------------------------- help (MT-13)

/** Only numbers, never a point or a cell (AJU-08). */
export type Hint =
	| { code: 'minLevelsLeft'; height: number; levels: number }
	| { code: 'tallestColumn'; column: number; height: number }
	| { code: 'idlePoints' }
	| { code: 'cpaReady' };

/** What Dadda's method would do now (AJU-04). */
export type NextMove =
	| { move: 'formCell'; kind: CellKind; points: number[] }
	| { move: 'concludeLevel' }
	| { move: 'closeWithCpa' }
	| { move: 'complete' };

export interface LowerBound {
	dots: number;
	outputWidth: number;
	value: number;
}

/** Revealed help steps (AJU-07). */
export interface HelpLog {
	hints: number;
	nextMoves: number;
	lowerBound: number;
	lowerBoundPath: number;
	solution: number;
	solutionPath: number;
	/** Times the solution replaced the circuit (AJU-09). */
	solutionApplied: number;
	/** The same three counts for Wallace's solution (AJU-10). */
	wallace: number;
	wallacePath: number;
	wallaceApplied: number;
	/** The same three counts for Dadda (Parhami) (AJU-13). */
	parhami: number;
	parhamiPath: number;
	parhamiApplied: number;
	/** The same three counts for the optimal circuit of a profile, and the block name (AJU-12). */
	optimal: number;
	optimalPath: number;
	optimalApplied: number;
	block: number;
	/** The same three counts for the optimizer's options (AJU-14). */
	optimizer: number;
	optimizerPath: number;
	optimizerApplied: number;
}

/** The method of an automatic solution (AJU-05, AJU-10, AJU-13), and the optimal circuit
 *  of a height profile (AJU-12). */
export type Method = 'dadda' | 'parhami' | 'wallace' | 'optimal';

/** The methods named after their authors: the same name in every language. */
export type NamedMethod = Exclude<Method, 'optimal'>;
export const METHOD_NAME: Record<NamedMethod, string> = {
	dadda: 'Dadda',
	parhami: 'Dadda (Parhami)',
	wallace: 'Wallace'
};

const WASM_METHOD: Record<Method, SolutionMethod> = {
	dadda: SolutionMethod.Dadda,
	parhami: SolutionMethod.Parhami,
	wallace: SolutionMethod.Wallace,
	optimal: SolutionMethod.Optimal
};

/** Whether the optimal circuit of the profile can be shown (AJU-12); 'pending' while the
 *  search runs in the worker (MT-42). */
export type OptimalSearch = 'ok' | 'tooLarge' | 'noCircuit' | 'pending';

/** How the optimizer found its options (AJU-14): an exact search over every area up to
 *  the heuristic's largest, an exact one up to `upTo` (hundredths of A_FA), or only the
 *  heuristic. */
export type OptimizerMode =
	{ mode: 'exact' } | { mode: 'exactUpTo'; upTo: number } | { mode: 'heuristic' };

/** The compressors a preference allows (AJU-15): FA and HA, up to the 7:3, the 15:4 or the
 *  31:5. */
export type Preference = 'faHa' | 'upTo73' | 'upTo154' | 'upTo315';

/** The optimizer's options once revealed: how they were found and how many there are
 *  (options 0 to count - 1), and the preferences that have a circuit (AJU-15). */
export type Optimizer = OptimizerMode & { count: number; preferred: Preference[] };

/** A preference's circuit: its index among the optimizer's options and whether an option
 *  dominates it (AJU-15). */
export interface PreferredCircuit {
	index: number;
	dominated: boolean;
}

/** The known block a profile describes (AJU-12). */
export type Block =
	| { code: 'fullAdder' | 'halfAdder' | 'counter' | 'compressor' }
	| { code: 'adder' | 'adderWithCarryIn' | 'carrySave'; bits: number };

// ---------------------------------------------------------------- exercise file (MT-15a)

/** The width challenge: the answer given, or null when the user gave up (EXP-10). */
export interface WidthReveal {
	answer: number | null;
	path: boolean;
}

/** How far a two-step help was revealed (GER-03). */
export type RevealStage = 'none' | 'result' | 'path';

export interface Revealed {
	width: WidthReveal | null;
	lowerBound: RevealStage;
	solution: RevealStage;
	wallace: RevealStage;
	parhami: RevealStage;
	optimal: RevealStage;
	optimizer: RevealStage;
	block: boolean;
}

/** Why an exercise file cannot be opened (SAL-03). */
export type ExerciseError =
	| { code: 'malformed'; detail: string }
	| { code: 'notExercise' }
	| { code: 'oldSchema'; found: number }
	| { code: 'futureSchema'; found: number }
	| { code: 'badExpression' }
	| { code: 'inconsistentCell'; level: number; position: number }
	| { code: 'inconsistentLevel'; level: number }
	| { code: 'inconsistentReveals' };

export type RestoreResult =
	{ ok: true; session: CompressionSession } | { ok: false; error: ExerciseError };

// ---------------------------------------------------------------- diagram (MT-14a)

/** The input and AND block, a cell number, or result bit `R<j>`. */
export type DiagramEnd = 'inputs' | number | `R${number}`;

export interface DiagramBlock {
	cell: number;
	kind: CellKind;
	/** 0 is the input block; cells over level n sit in row n + 1. */
	row: number;
	column: number;
	/** Position among the blocks of the same row and column. */
	slot: number;
}

/** The block diagram of the concluded levels (spec 05). */
export interface Diagram {
	complete: boolean;
	outputWidth: number;
	rows: number;
	andGates: number;
	blocks: DiagramBlock[];
	edges: { from: DiagramEnd; to: DiagramEnd; label: string }[];
	/** Wire behind each R_j once complete; null is a constant 0. */
	outputs: (string | null)[];
	critical: number[];
	ands: { ident: string; factors: string[] }[];
}

/** One row of the wiring table (DIA-04). */
export interface WiringRow {
	cell: string;
	/** Null for the CPA. */
	level: number | null;
	column: number;
	/** x, y, z (z null for an HA), or the 7 or 15 inputs of a counter. */
	inputs: (string | null)[];
	sum: string;
	sumResult: number | null;
	carry: string | null;
	carryResult: number | null;
	/** Bits 2 and up of a counter and the result bit each drives. */
	upper: { name: string; result: number | null }[];
}

/** One row of the height table (CMP-18): `heights[j]` is the height of column 2^j. */
export interface HeightRow {
	level: number;
	kind: 'level' | 'cpa' | 'current' | 'result';
	heights: number[];
	fa: number;
	ha: number;
	c73: number;
	c154: number;
	c315: number;
}

/** Words of the height table's Markdown, in the interface's language. */
export interface HeightHeaders {
	level: string;
	current: string;
	result: string;
}

export interface TableHeaders {
	cell: string;
	level: string;
	column: string;
	sum: string;
	carry: string;
	/** Used when the table has a counter: all inputs in one column, bits 2 and up in another. */
	inputs: string;
	upper: string;
}

// ------------------------------------------------- verification and VHDL (MT-14b)

/** First failing vector (VER-03). Values are decimal strings. */
export interface Counterexample {
	inputs: { var: string; value: string }[];
	expected: string;
	obtained: string;
	/** Result bits where the circuit disagrees with the expression. */
	differing: number[];
}

export interface VerificationProgress {
	checked: number;
	total: number;
	coverage: 'exhaustive' | 'sample';
	done: boolean;
	counterexample: Counterexample | null;
}

export interface VhdlFile {
	name: string;
	contents: string;
}

export type VhdlLanguage = 'pt-br' | 'en';

/** Whether the DE2 board files are included (spec 10, PLA-01). */
export type BoardFit =
	| { fits: true }
	| { fits: false; reason: 'tooManyInputs'; bits: number; max: number }
	| { fits: false; reason: 'tooWide'; width: number; max: number };

export type VhdlResult =
	| { ok: true; files: VhdlFile[]; board: BoardFit }
	| { ok: false; error: 'notComplete' | 'invalidName' };

/** A compression in progress, held by the core (MT-12a, MT-12b, MT-13, MT-14). */
export interface CompressionSession {
	snapshot(): Snapshot;
	formCell(ids: number[]): ActionResult;
	concludeLevel(): ActionResult;
	closeWithCpa(): ActionResult;
	goToLevel(level: number): ActionResult;
	undo(): boolean;
	redo(): boolean;
	/** Each help call is a reveal, counted by the core: call it only after confirmation. */
	hint(): Hint | null;
	nextMove(): NextMove;
	lowerBound(path: boolean): LowerBound;
	/** The solution of `method` from level 0, as a separate session; free it after use. */
	solution(path: boolean, method: Method): CompressionSession;
	/** Replaces the circuit with the solution of `method` as one undo step (AJU-09, AJU-10);
	 *  false before step 2 of that solution, or when the circuit already is it. Counted
	 *  when true. */
	applySolution(method: Method): boolean;
	helpLog(): HelpLog;
	diagram(): Diagram;
	wiringTable(): WiringRow[];
	wiringTableMarkdown(headers: TableHeaders): string;
	/** Heights of every level so far, then the current level or the result (CMP-18). */
	heightTable(): HeightRow[];
	heightTableMarkdown(headers: HeightHeaders): string;
	/** The complete circuit for the verification worker, or null while incomplete. */
	netlist(): string | null;
	vhdl(name: string, language: VhdlLanguage): VhdlResult;
	/** The exercise as a JSON file (SAL-02). */
	exercise(): string;
	/** What the exercise was opened with. */
	expression(): string;
	widths(): Record<string, number>;
	/** The width challenge was answered, or given up with null; only the first call counts. */
	revealWidth(answer: number | null): void;
	/** Step 2 of the width; false before step 1. */
	revealWidthPath(): boolean;
	revealed(): Revealed;
	/** Already revealed helps, again and uncounted; null before their reveal. */
	shownLowerBound(): LowerBound | null;
	shownSolution(method: Method): CompressionSession | null;
	/** Whether the profile's optimum can be shown; null without a profile. Reveals,
	 *  counts and searches nothing (AJU-12, MT-42). */
	optimalSearch(): OptimalSearch | null;
	/** What the worker needs to search the optimum (`searchOptimal` in `optimal.ts`); null
	 *  without a profile. */
	optimalRequest(): string | null;
	/** Takes the worker's answer; null, keeping nothing, when it is stale or invalid. */
	adoptOptimal(result: string): OptimalSearch | null;
	/** Searches here, on the main thread: the fallback without a worker. */
	searchOptimal(): OptimalSearch | null;
	/** 'pending' until the optimizer's search ended under the current costs (AJU-14).
	 *  Reveals, counts and searches nothing. */
	optimizerSearch(): 'pending' | 'ok';
	/** What the worker needs to run the optimizer (`searchOptimizer`). */
	optimizerRequest(): string;
	/** Takes the worker's answer: 'ok', or null, keeping nothing, when stale or invalid. */
	adoptOptimizer(result: string): 'ok' | null;
	/** Runs the optimizer here, on the main thread: the fallback without a worker. */
	searchOptimizer(): 'pending' | 'ok';
	/** Step 1 (or, with `path`, step 2) of the optimizer: a counted reveal; null, uncounted,
	 *  while the search runs, and for step 2 before step 1. */
	optimizer(path: boolean): Optimizer | null;
	/** The options again, uncounted, once step 1 was revealed; null otherwise. */
	shownOptimizer(): Optimizer | null;
	/** The circuit of preference `p` after step 1, replayed on the first call (AJU-15); null
	 *  before, for none or when the session refused it. Uncounted. */
	optimizerPreferred(p: Preference): PreferredCircuit | null;
	/** Option `index` as a separate session, uncounted, after step 1; free it after use. */
	optimizerOption(index: number): CompressionSession | null;
	/** Replaces the circuit with option `index` as one undo step; false before step 2, or
	 *  when the circuit already is it. Counted when true. */
	applyOptimizerOption(index: number): boolean;
	/** The block the profile describes: a counted reveal (AJU-12); null without a profile. */
	block(): Block | null;
	/** The block again, uncounted, once revealed; null before that. */
	shownBlock(): Block | null;
	/** Area and delay of FA and HA, in hundredths (GER-12). */
	costs(): Costs;
	/** Recomputes readiness, metrics and solutions under new costs; false, with nothing
	 *  changed, when a cost is not a whole number from 1 to 10 000. Not an undo step. */
	setCosts(costs: Costs): boolean;
	/** Releases the WASM memory; the session is unusable afterwards. */
	free(): void;
}

export interface Core {
	version: string;
	buildMatrix(src: string, widths: Record<string, number>): BuildResult;
	/** Opens a compression session; call it only after `buildMatrix` succeeded. */
	openSession(src: string, widths: Record<string, number>): CompressionSession;
	/** Opens an exercise file, or says why it cannot (SAL-03). */
	restoreSession(file: string): RestoreResult;
}

function wrap(s: Session): CompressionSession {
	return {
		snapshot: () => JSON.parse(s.snapshot()),
		formCell: (ids) => JSON.parse(s.formCell(JSON.stringify(ids))),
		concludeLevel: () => JSON.parse(s.concludeLevel()),
		closeWithCpa: () => JSON.parse(s.closeWithCpa()),
		goToLevel: (level) => JSON.parse(s.goToLevel(level)),
		undo: () => s.undo(),
		redo: () => s.redo(),
		hint: () => JSON.parse(s.hint()).hint,
		nextMove: () => JSON.parse(s.nextMove()),
		lowerBound: (path) => JSON.parse(s.lowerBound(path)),
		solution: (path, method) => wrap(s.solution(path, WASM_METHOD[method])),
		applySolution: (method) => s.applySolution(WASM_METHOD[method]),
		helpLog: () => JSON.parse(s.helpLog()),
		diagram: () => JSON.parse(s.diagram()),
		wiringTable: () => JSON.parse(s.wiringTable()),
		wiringTableMarkdown: (headers) => s.wiringTableMarkdown(JSON.stringify(headers)),
		heightTable: () => JSON.parse(s.heightTable()),
		heightTableMarkdown: (headers) => s.heightTableMarkdown(JSON.stringify(headers)),
		netlist: () => s.netlist() ?? null,
		vhdl: (name, language) => JSON.parse(s.vhdl(name, language)),
		exercise: () => s.exercise(),
		expression: () => s.expression(),
		widths: () => JSON.parse(s.widths()),
		revealWidth: (answer) => s.revealWidth(answer),
		revealWidthPath: () => s.revealWidthPath(),
		revealed: () => JSON.parse(s.revealed()),
		shownLowerBound: () => {
			const b = s.shownLowerBound();
			return b === undefined ? null : JSON.parse(b);
		},
		shownSolution: (method) => {
			const o = s.shownSolution(WASM_METHOD[method]);
			return o === undefined ? null : wrap(o);
		},
		optimalSearch: () => (s.optimalSearch() as OptimalSearch | undefined) ?? null,
		optimalRequest: () => s.optimalRequest() ?? null,
		adoptOptimal: (result) => (s.adoptOptimal(result) as OptimalSearch | undefined) ?? null,
		searchOptimal: () => (s.searchOptimal() as OptimalSearch | undefined) ?? null,
		optimizerSearch: () => s.optimizerSearch() as 'pending' | 'ok',
		optimizerRequest: () => s.optimizerRequest(),
		adoptOptimizer: (result) => (s.adoptOptimizer(result) as 'ok' | undefined) ?? null,
		searchOptimizer: () => s.searchOptimizer() as 'pending' | 'ok',
		optimizer: (path) => {
			const o = s.optimizer(path);
			return o === undefined ? null : JSON.parse(o);
		},
		shownOptimizer: () => {
			const o = s.shownOptimizer();
			return o === undefined ? null : JSON.parse(o);
		},
		optimizerPreferred: (p) => {
			const o = s.optimizerPreferred(p);
			return o === undefined ? null : JSON.parse(o);
		},
		optimizerOption: (index) => {
			const o = s.optimizerOption(index);
			return o === undefined ? null : wrap(o);
		},
		applyOptimizerOption: (index) => s.applyOptimizerOption(index),
		block: () => JSON.parse(s.block()),
		shownBlock: () => {
			const b = s.shownBlock();
			return b === undefined ? null : JSON.parse(b);
		},
		costs: () => JSON.parse(s.costs()),
		setCosts: (costs) => s.setCosts(JSON.stringify(costs)),
		free: () => s.free()
	};
}

export async function loadCore(): Promise<Core> {
	await init();
	return {
		version: coreVersion(),
		buildMatrix: (src, widths) => JSON.parse(wasmBuildMatrix(src, JSON.stringify(widths))),
		openSession: (src, widths) => wrap(Session.open(src, JSON.stringify(widths))),
		restoreSession: (file) => {
			try {
				return { ok: true, session: wrap(Session.restore(file)) };
			} catch (e) {
				return { ok: false, error: JSON.parse(String(e)) };
			}
		}
	};
}
