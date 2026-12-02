<!-- Caminho relativo: app/web/src/lib/components/OptimizerHelp.svelte -->
<!-- The optimizer (AJU-14, MT-46): the circuits not dominated in area and delay, under the
     costs in force, searched in the worker when the exercise opens and after new costs.
     Two steps, each confirmed and counted (GER-03): the metrics of every option, which also
     enter the comparison, then their levels, each option with its own "use" (AJU-09).
     The student's circuit is untouched until then. A reopened exercise shows what was
     already revealed, uncounted (SAL-02). Once step 1 is shown, a preferred compression
     adds its circuit, marked when an option dominates it, with the same steps (AJU-15). -->
<script lang="ts">
	import { unitNames } from '#lib/units.ts';
	import { untrack } from 'svelte';
	import type { CompressionSession, Optimizer, Snapshot } from '#lib/core.ts';
	import { cellName } from '#lib/cells.ts';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale } from '#lib/paraglide/runtime.js';
	import { formatHundredths } from '#lib/levels.ts';
	import type { ViewMode } from '#lib/view.ts';
	import {
		CHOICES,
		choiceLabel,
		chosen,
		preferenceName,
		type PreferenceChoice
	} from '#lib/preference.ts';
	import ConfirmDialog from './ConfirmDialog.svelte';
	import LevelPanel from './LevelPanel.svelte';
	import { DOCS } from '#lib/docs.ts';

	let {
		session,
		view,
		search,
		onhelp,
		onapply,
		preference = $bindable('auto'),
		readOnly = false
	}: {
		session: CompressionSession;
		view: ViewMode;
		/** Whether the search ended under the current costs. */
		search: 'pending' | 'ok';
		onhelp: () => void;
		/** The circuit was replaced by an option or the preferred circuit; `text` says which. */
		onapply: (text: string) => void;
		/** The preferred compression (AJU-15), shared with the comparison. */
		preference?: PreferenceChoice;
		/** Below 768 px (GER-10): the circuit cannot be changed from here either. */
		readOnly?: boolean;
	} = $props();

	let askDialog: ConfirmDialog;
	let pathDialog: ConfirmDialog;
	let useDialog: ConfirmDialog;
	let usePreferredDialog: ConfirmDialog;
	let useN = $state(1);
	const selectId = $props.id();

	// The parent re-creates this component for each session and set of costs; the end of a
	// search comes as `search`, and what a reopened exercise had revealed is read then.
	let shown = $state.raw<Optimizer | null>(untrack(() => session.shownOptimizer()));
	let path = $state(untrack(() => session.revealed().optimizer === 'path'));
	$effect(() => {
		if (search === 'ok') shown = untrack(() => session.shownOptimizer());
	});

	/** Reads an option's snapshot and frees its WASM session right away. */
	function read(s: CompressionSession): Snapshot {
		try {
			return s.snapshot();
		} finally {
			s.free();
		}
	}

	const options = $derived.by((): Snapshot[] => {
		if (!shown) return [];
		return Array.from({ length: shown.count }, (_, i) => read(session.optimizerOption(i)!));
	});

	// The chosen preference's circuit, read like an option.
	const pick = $derived(chosen(session, shown, preference));
	const preferred = $derived.by((): Snapshot | null => {
		if (!pick) return null;
		const s = session.optimizerOption(pick.index);
		return s ? read(s) : null;
	});

	const hundredths = (n: number) => formatHundredths(n, getLocale());
	// The parent re-creates this component for each set of costs, so their units hold.
	const units = unitNames(untrack(() => session.snapshot().costs.units));

	function mode(o: Optimizer): string {
		switch (o.mode) {
			case 'exact':
				return m.optimizer_mode_exact();
			case 'exactUpTo':
				return m.optimizer_mode_exact_up_to({ area: hundredths(o.upTo), ...units });
			case 'heuristic':
				return m.optimizer_mode_heuristic();
		}
	}

	function cellsOf(s: Snapshot): string {
		const k = s.metrics;
		return [
			`${k.fa} FA`,
			`${k.ha} HA`,
			...(k.c73 > 0 ? [`${k.c73} 7:3`] : []),
			...(k.c154 > 0 ? [`${k.c154} 15:4`] : []),
			...(k.c315 > 0 ? [`${k.c315} 31:5`] : [])
		].join(', ');
	}

	function preferredSummary(s: Snapshot, name: string): string {
		const args = {
			name,
			levels: s.levels.filter((l) => !l.cpa).length,
			cells: cellsOf(s),
			area: hundredths(s.metrics.area),
			delay: hundredths(s.metrics.delay),
			...unitNames(s.costs.units)
		};
		return s.levels.some((l) => l.cpa)
			? m.optimizer_preferred_cpa(args)
			: m.optimizer_preferred(args);
	}

	function summary(s: Snapshot, n: number): string {
		const k = s.metrics;
		const args = {
			n,
			levels: s.levels.filter((l) => !l.cpa).length,
			cells: cellsOf(s),
			area: hundredths(k.area),
			delay: hundredths(k.delay),
			...unitNames(s.costs.units)
		};
		return s.levels.some((l) => l.cpa) ? m.optimizer_option_cpa(args) : m.optimizer_option(args);
	}

	async function ask() {
		if (!(await askDialog.ask())) return;
		shown = session.optimizer(false);
		onhelp();
	}

	async function askPath() {
		if (!(await pathDialog.ask())) return;
		if (session.optimizer(true)) path = true;
		onhelp();
	}

	async function use(n: number) {
		useN = n;
		if (!(await useDialog.ask())) return;
		if (session.applyOptimizerOption(n - 1)) onapply(m.optimizer_applied({ n }));
	}

	async function usePreferred() {
		if (!pick || !(await usePreferredDialog.ask())) return;
		if (session.applyOptimizerOption(pick.index)) onapply(m.optimizer_preferred_applied());
	}
</script>

{#if search === 'pending'}
	<p class="note searching" role="status" data-testid="optimizer-searching">
		<progress aria-label={m.optimizer_searching()}></progress>
		{m.optimizer_searching()}
	</p>
{:else}
	<div class="buttons">
		<button type="button" class="secondary" onclick={ask}>{m.optimizer_ask()}</button>
		{#if shown && !path}
			<button type="button" class="secondary" onclick={askPath}>{m.optimizer_ask_path()}</button>
		{/if}
	</div>
{/if}

{#if shown}
	<p class="note" data-testid="optimizer-mode">{mode(shown)}</p>
	<p class="note">
		<a href={DOCS.optimizer} target="_blank" rel="external noopener noreferrer"
			>{m.optimizer_doc_link()}</a
		>
	</p>
	<ol class="options" data-testid="optimizer-options">
		{#each options as o, i (i)}
			<li data-testid={`optimizer-option-${i + 1}`}>{summary(o, i + 1)}</li>
		{/each}
	</ol>
	<div class="preference">
		<label for={`${selectId}-preference`}>{m.optimizer_preference_label()}</label>
		<select id={`${selectId}-preference`} bind:value={preference}>
			{#each CHOICES as c (c)}
				<option value={c}>{choiceLabel(c)}</option>
			{/each}
		</select>
	</div>
	{#if pick && preferred}
		<p class="note" data-testid="optimizer-preference-rule">{m.optimizer_preference_rule()}</p>
		<p data-testid="optimizer-preferred">
			{preferredSummary(preferred, preferenceName(pick.preference))}
		</p>
		<p class="note" data-testid="optimizer-preferred-mark">
			{pick.dominated ? m.optimizer_preferred_dominated() : m.optimizer_preferred_front()}
		</p>
	{/if}
	{#if path}
		<section class="solution" data-testid="optimizer" aria-label={m.optimizer_title()}>
			<h3>{m.optimizer_title()}</h3>
			<p data-testid="optimizer-rule">{m.optimizer_rule()}</p>
			{#each options as o, i (i)}
				{@const n = i + 1}
				{@const top = o.heights.length - 1}
				<section
					class="option"
					data-testid={`optimizer-${n}`}
					aria-label={m.optimizer_option_title({ n })}
				>
					<h4>{m.optimizer_option_title({ n })}</h4>
					{#each o.levels as level, l (l)}
						<LevelPanel
							title={level.cpa
								? m.optimizer_cpa({ n, level: l })
								: m.optimizer_level({ n, level: l })}
							testid={`optimizer-${n}-level-${l}`}
							points={level.points}
							groups={level.cells.map((c) => ({ ...c, label: cellName(c) }))}
							{top}
							{view}
						/>
					{/each}
					<LevelPanel
						title={o.result ? m.optimizer_result({ n }) : m.optimizer_output({ n })}
						testid={`optimizer-${n}-result`}
						points={o.current.points}
						groups={[]}
						{top}
						{view}
						result={o.result}
					/>
					{#if !readOnly}
						<div class="buttons">
							<button type="button" class="secondary" onclick={() => use(n)}>
								{m.optimizer_use({ n })}
							</button>
						</div>
					{/if}
				</section>
			{/each}
			{#if pick && preferred}
				{@const top = preferred.heights.length - 1}
				{@const name = preferenceName(pick.preference)}
				<section
					class="option"
					data-testid="optimizer-preferred-path"
					aria-label={m.optimizer_preferred_title({ name })}
				>
					<h4>{m.optimizer_preferred_title({ name })}</h4>
					{#each preferred.levels as level, l (l)}
						<LevelPanel
							title={level.cpa
								? m.optimizer_preferred_cpa_level({ level: l })
								: m.optimizer_preferred_level({ level: l })}
							testid={`optimizer-preferred-level-${l}`}
							points={level.points}
							groups={level.cells.map((c) => ({ ...c, label: cellName(c) }))}
							{top}
							{view}
						/>
					{/each}
					<LevelPanel
						title={preferred.result
							? m.optimizer_preferred_result()
							: m.optimizer_preferred_output()}
						testid="optimizer-preferred-result"
						points={preferred.current.points}
						groups={[]}
						{top}
						{view}
						result={preferred.result}
					/>
					{#if !readOnly}
						<div class="buttons">
							<button type="button" class="secondary" onclick={usePreferred}>
								{m.optimizer_use_preferred()}
							</button>
						</div>
					{/if}
				</section>
			{/if}
		</section>
	{/if}
{/if}

<ConfirmDialog
	bind:this={askDialog}
	title={m.optimizer_confirm_title()}
	body={m.optimizer_confirm_body()}
/>
<ConfirmDialog
	bind:this={pathDialog}
	title={m.optimizer_confirm_path_title()}
	body={m.confirm_solution_path_body()}
/>
<ConfirmDialog
	bind:this={usePreferredDialog}
	title={m.optimizer_confirm_use_preferred_title()}
	body={m.optimizer_confirm_use_body()}
	confirmLabel={m.confirm_use_solution_ok()}
/>
<ConfirmDialog
	bind:this={useDialog}
	title={m.optimizer_confirm_use_title({ n: useN })}
	body={m.optimizer_confirm_use_body()}
	confirmLabel={m.confirm_use_solution_ok()}
/>

<style>
	button {
		font: inherit;
		padding: var(--space-1) var(--space-3);
		border-radius: var(--radius);
		border: 1px solid var(--color-accent);
		background: transparent;
		color: var(--color-accent);
		cursor: pointer;
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	p {
		margin: 0;
	}
	.note {
		color: var(--color-muted);
	}
	.preference {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	select {
		font: inherit;
		max-width: 100%;
	}
	.options {
		margin: 0;
		padding-left: var(--space-4);
	}
	.solution,
	.option {
		display: grid;
		gap: var(--space-2);
	}
	.solution {
		padding: var(--space-3);
		border: 1px dashed var(--color-border);
		border-radius: var(--radius);
	}
	h3,
	h4 {
		margin: 0;
		font-size: 1rem;
	}
	.searching {
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}
	.searching progress {
		width: 6rem;
	}
</style>
