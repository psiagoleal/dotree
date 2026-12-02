<!-- Caminho relativo: app/web/src/lib/components/Unit.svelte -->
<!-- MT-58: the unit of an area or a delay in force: A_FA and T_FA with the FA as a
     subscript, or the absolute unit as text. -->
<script lang="ts">
	import type { CostUnits } from '#lib/core.ts';
	import { unitNames } from '#lib/units.ts';

	let { kind, units }: { kind: 'area' | 'delay'; units: CostUnits | undefined } = $props();
	const names = $derived(unitNames(units));
</script>

{#if units === undefined}{kind === 'area' ? 'A' : 'T'}<sub>FA</sub>{:else}{kind === 'area'
		? names.areaUnit
		: names.delayUnit}{/if}
