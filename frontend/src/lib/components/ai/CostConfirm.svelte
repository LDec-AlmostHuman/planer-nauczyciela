<script lang="ts">
	// Phase 22 (2026-12-10), B7: the tick next to generate buttons when a paid API key is used.
	import { t } from '#lib/i18n/translations.ts';
	import type { CostGate } from '#lib/cost.svelte.ts';

	let { gate, disabled = false }: { gate: CostGate; disabled?: boolean } = $props();
</script>

{#if gate.who}
	<label class="cost">
		<input type="checkbox" bind:checked={gate.ticked} {disabled} />
		<span>{t(gate.who === 'own' ? 'ai.costOwn' : 'ai.costSchool')}</span>
	</label>
{/if}

<style>
	.cost { display: inline-flex; gap: 0.45rem; align-items: center; font-size: 0.9rem; cursor: pointer; }
	.cost input { margin: 0; flex: none; }
</style>
