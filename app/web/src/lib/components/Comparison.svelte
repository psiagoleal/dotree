<!-- Caminho relativo: app/web/src/lib/components/Comparison.svelte -->
<!-- MT-38 (minimal): the student's circuit side by side with the automatic solutions already
     revealed. It reveals nothing new (GER-01): a solution enters with step 1 of its help (its
     metrics) and its height table with step 2 (its levels); nothing here is counted.
     MT-51 (AJU-16): which solutions are shown, their order, the smallest value of each cost
     row and the difference to the student's circuit. A choice of the page, like the
     preferred compression: it counts nothing and does not go in the file. -->
<script lang="ts">
	import { unitNames } from '#lib/units.ts';
	import type { CompressionSession, HelpLog, Method, Snapshot } from '#lib/core.ts';
	import { STAGE_KEY, methodTexts } from '#lib/methods.ts';
	import {
		SORT_KEYS,
		difference,
		figures,
		nonDominated,
		smallest,
		sortedIndices,
		type Figures,
		type SortKey
	} from '#lib/comparison.ts';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale } from '#lib/paraglide/runtime.js';
	import HeightTable from './HeightTable.svelte';
	import { chosen, preferenceName, type PreferenceChoice } from '#lib/preference.ts';

	let {
		session,
		snap,
		helps,
		preference = 'auto'
	}: {
		session: CompressionSession;
		/** The student's latest snapshot. */
		snap: Snapshot;
		/** The help log: a new one means a solution may have been revealed. */
		helps: HelpLog;
		/** The optimizer's preferred compression (AJU-15): its circuit gets a column. */
		preference?: PreferenceChoice;
	} = $props();

	const id = $props.id();
	// The optimal solution exists only for a height profile (AJU-12).
	const METHODS: Method[] = $derived(
		snap.profile ? ['dadda', 'parhami', 'wallace', 'optimal'] : ['dadda', 'parhami', 'wallace']
	);

	interface Shown {
		key: string;
		label: string;
		snap: Snapshot;
		heights: ReturnType<CompressionSession['heightTable']> | null;
		/** The solution again, uncounted, for its height table's Markdown. */
		again: () => CompressionSession | null;
		heightsTitle: string;
		heightsExport: string;
	}

	/** Reads what `open` gives and frees it; nothing when it gives nothing. */
	function reading<T>(open: () => CompressionSession | null, use: (s: CompressionSession) => T) {
		const s = open();
		if (!s) return null;
		try {
			return use(s);
		} finally {
			s.free();
		}
	}

	/** The solutions already revealed, read again uncounted. They depend on the matrix and
	 *  the costs (GER-12); METHODS reads the snapshot, so they are read again with each. */
	const shown = $derived.by((): Shown[] => {
		void helps;
		const revealed = session.revealed();
		const methods = METHODS.flatMap((method): Shown[] => {
			const again = () => session.shownSolution(method);
			const path = revealed[STAGE_KEY[method]] === 'path';
			const t = methodTexts(method);
			const one = reading(again, (s) => ({
				key: method,
				label: t.comparison,
				snap: s.snapshot(),
				heights: path ? s.heightTable() : null,
				again,
				heightsTitle: t.heightsTitle,
				heightsExport: t.heightsExport
			}));
			return one ? [one] : [];
		});
		// The optimizer's options (AJU-14): with step 1, and their height tables with step 2.
		const optimizer = session.shownOptimizer();
		const path = revealed.optimizer === 'path';
		const options = Array.from({ length: optimizer?.count ?? 0 }, (_, i): Shown[] => {
			const n = i + 1;
			const again = () => session.optimizerOption(i);
			const one = reading(again, (s) => ({
				key: `optimizer-${n}`,
				label: m.comparison_optimizer({ n }),
				snap: s.snapshot(),
				heights: path ? s.heightTable() : null,
				again,
				heightsTitle: m.comparison_heights_title_optimizer({ n }),
				heightsExport: m.comparison_heights_export_optimizer({ n })
			}));
			return one ? [one] : [];
		}).flat();
		// The preferred circuit (AJU-15), like an option.
		const pick = chosen(session, optimizer, preference);
		const preferred = pick
			? reading(
					() => session.optimizerOption(pick.index),
					(s): Shown => {
						const name = preferenceName(pick.preference);
						return {
							key: 'optimizer-preferred',
							label: m.comparison_preferred({ name }),
							snap: s.snapshot(),
							heights: path ? s.heightTable() : null,
							again: () => session.optimizerOption(pick.index),
							heightsTitle: m.comparison_heights_title_preferred({ name }),
							heightsExport: m.comparison_heights_export_preferred({ name })
						};
					}
				)
			: null;
		return [...methods, ...options, ...(preferred ? [preferred] : [])];
	});

	// AJU-16: the solutions left out of the table (by key), and their order.
	let hidden = $state<string[]>([]);
	let sortKey = $state<SortKey>('shown');
	let differences = $state(false);
	const SORT_LABELS: Record<SortKey, () => string> = {
		shown: m.comparison_sort_shown,
		area: m.comparison_sort_area,
		delay: m.comparison_sort_delay,
		areaDelay: m.comparison_sort_area_delay,
		levels: m.comparison_sort_levels
	};
	function toggle(key: string) {
		hidden = hidden.includes(key) ? hidden.filter((k) => k !== key) : [...hidden, key];
	}

	const student = $derived(figures(snap));
	const solutions = $derived(
		shown.map((s) => ({ key: s.key, label: s.label, f: figures(s.snap) }))
	);
	// The frontier is among every circuit revealed, whatever the table shows.
	const frontier = $derived(nonDominated([student, ...solutions.map((s) => s.f)]));
	const columns = $derived.by(() => {
		const kept = solutions
			.map((s, i) => ({ ...s, pareto: frontier[i + 1] }))
			.filter((s) => !hidden.includes(s.key));
		return [
			{
				label: student.complete ? m.comparison_student() : m.comparison_student_incomplete(),
				f: student,
				pareto: frontier[0]
			},
			...sortedIndices(
				kept.map((s) => s.f),
				sortKey
			).map((i) => kept[i])
		];
	});
	const pareto = $derived(columns.map((c) => c.pareto));
	const missing = $derived(METHODS.filter((method) => !shown.some((s) => s.key === method)));
	const optimizerMissing = $derived(!shown.some((s) => s.key.startsWith('optimizer-')));

	const number = $derived(
		new Intl.NumberFormat(getLocale() === 'pt-br' ? 'pt-BR' : 'en', { maximumFractionDigits: 2 })
	);
	// The 7:3 and 15:4 rows appear only when a column used counters, and the 31:5 row only
	// when a column used a 31:5 (CMP-20).
	const c315 = $derived(columns.some((c) => c.f.c315 > 0));
	const counters = $derived(c315 || columns.some((c) => c.f.c73 + c.f.c154 > 0));
	/** A row: its label, its value, and whether it is a cost, where smaller is better
	 *  (AJU-16). A count of cells of one kind is not better smaller by itself. */
	type Row = [() => string, (f: Figures) => number | null, boolean];
	const ROWS = $derived<Row[]>([
		[() => m.comparison_area(unitNames(snap.costs.units)), (f) => f.area, true],
		[() => m.comparison_delay(unitNames(snap.costs.units)), (f) => f.delay, true],
		[() => 'FA', (f) => f.fa, false],
		[() => 'HA', (f) => f.ha, false],
		...(counters
			? ([
					[() => '7:3', (f) => f.c73, false],
					[() => '15:4', (f) => f.c154, false]
				] as Row[])
			: []),
		...(c315 ? ([[() => '31:5', (f) => f.c315, false]] as Row[]) : []),
		[() => 'AND', (f) => f.andGates, false],
		[m.comparison_levels, (f) => f.levels, true],
		[m.comparison_cpa_width, (f) => f.cpaWidth, false],
		[m.comparison_critical, (f) => f.critical, false],
		[m.comparison_area_delay, (f) => f.areaDelay, true],
		[m.comparison_area_delay2, (f) => f.areaDelay2, true]
	]);
	const show = (v: number | null) => (v === null ? '—' : number.format(v));
	/** The cells of a row: the value, whether it is the smallest of a cost row, and the
	 *  difference to the student when asked for and the student's circuit is complete. */
	function line([, value, cost]: Row) {
		const values = columns.map((c) => value(c.f));
		const least = cost
			? smallest(
					values,
					columns.map((c) => c.f.complete)
				)
			: values.map(() => false);
		return values.map((v, i) => ({
			text: show(v),
			best: least[i],
			delta: differences && student.complete && i > 0 ? difference(v, values[0], number) : null
		}));
	}
	const yesNo = (v: boolean | null) =>
		v === null ? '—' : v ? m.comparison_yes() : m.comparison_no();

	/** The height table of a solution as Markdown, read again uncounted. */
	function markdown(again: () => CompressionSession | null) {
		return (headers: Parameters<CompressionSession['heightTableMarkdown']>[0]) =>
			reading(again, (s) => s.heightTableMarkdown(headers)) ?? '';
	}
</script>

<section class="comparison" aria-labelledby={`${id}-title`} data-testid="comparison">
	<h3 id={`${id}-title`}>{m.comparison_title()}</h3>
	{#if shown.length === 0}
		<p class="note" data-testid="comparison-empty">{m.comparison_empty()}</p>
	{:else}
		<div class="controls">
			<fieldset>
				<legend>{m.comparison_columns()}</legend>
				{#each solutions as s (s.key)}
					<label>
						<input
							type="checkbox"
							checked={!hidden.includes(s.key)}
							onchange={() => toggle(s.key)}
						/>
						{s.label}
					</label>
				{/each}
			</fieldset>
			<div class="order">
				<label for={`${id}-sort`}>{m.comparison_sort()}</label>
				<select id={`${id}-sort`} bind:value={sortKey}>
					{#each SORT_KEYS as k (k)}
						<option value={k}>{SORT_LABELS[k]()}</option>
					{/each}
				</select>
			</div>
			<label>
				<input type="checkbox" bind:checked={differences} />
				{m.comparison_differences()}
			</label>
		</div>
		{#if differences && !student.complete}
			<p class="note">{m.comparison_differences_incomplete()}</p>
		{/if}
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<div class="table-wrap" role="region" aria-label={m.comparison_title()} tabindex="0">
			<table data-testid="comparison-table" aria-labelledby={`${id}-title`}>
				<thead>
					<tr>
						<th scope="col">{m.comparison_measure()}</th>
						{#each columns as c, i (i)}
							<th scope="col">{c.label}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each ROWS as row, r (r)}
						<tr>
							<th scope="row">{row[0]()}</th>
							{#each line(row) as cell, i (i)}
								<td class:best={cell.best}
									>{cell.text}{#if cell.delta}<span class="delta">{` (${cell.delta})`}</span
										>{/if}</td
								>
							{/each}
						</tr>
					{/each}
					<tr>
						<th scope="row">{m.comparison_pareto()}</th>
						{#each pareto as p, i (i)}
							<td class:best={p === true}>{yesNo(p)}</td>
						{/each}
					</tr>
				</tbody>
			</table>
		</div>
		<p class="note">{m.comparison_best_note()}</p>
		<p class="note">{m.comparison_pareto_note()}</p>
		{#if shown.some((s) => s.key === 'dadda')}
			<p class="note">{m.comparison_dadda_note()}</p>
		{/if}
		{#if snap.profile}
			<p class="note">{m.comparison_profile_note()}</p>
		{/if}
		{#each missing as method (method)}
			<p class="note">{methodTexts(method).missing}</p>
		{/each}
		{#if optimizerMissing}
			<p class="note">{m.comparison_missing_optimizer()}</p>
		{/if}
		{#each shown as s (s.key)}
			{#if s.heights}
				<HeightTable
					rows={s.heights}
					markdown={markdown(s.again)}
					title={s.heightsTitle}
					exportLabel={s.heightsExport}
					filename={`dotree-alturas-${s.key}.md`}
					testid={`height-table-${s.key}`}
				/>
			{/if}
		{/each}
	{/if}
</section>

<style>
	.comparison {
		display: grid;
		gap: var(--space-2);
		margin-top: var(--space-3);
	}
	h3 {
		margin: 0;
		font-size: 1rem;
	}
	.note {
		margin: 0;
		color: var(--color-muted);
		font-size: 0.9rem;
	}
	.table-wrap {
		overflow-x: auto;
	}
	table {
		border-collapse: collapse;
		font-variant-numeric: tabular-nums;
		font-size: 0.9rem;
	}
	th,
	td {
		padding: 2px var(--space-2);
		border-bottom: 1px solid var(--color-border);
		text-align: right;
		white-space: nowrap;
	}
	th[scope='row'],
	thead th:first-child {
		text-align: left;
	}
	td.best {
		font-weight: 600;
	}
	.delta {
		color: var(--color-muted);
		font-weight: 400;
	}
	.controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-4);
	}
	fieldset {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-3);
		margin: 0;
		padding: var(--space-1) var(--space-2);
		border: 1px solid var(--color-border);
		border-radius: var(--radius);
	}
	legend {
		padding: 0 var(--space-1);
	}
	.order {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	select {
		font: inherit;
		max-width: 100%;
	}
</style>
