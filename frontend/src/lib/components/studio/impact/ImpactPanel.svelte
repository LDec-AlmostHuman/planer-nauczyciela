<script lang="ts">
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Design } from '#lib/studio-types.ts';
	import ImpactList from './ImpactList.svelte';

	/**
	 * Open impacts of the last edits (stored on the design): each place can be fixed with AI
	 * (queues an item job) or dismissed. Both answer with the design view.
	 */
	let {
		design,
		disabled,
		run
	}: {
		design: Design;
		disabled: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
	} = $props();
	// Phase 22 (B7): "Popraw z AI" - with a paid key, after the tick ("To jest w porządku" is free).
	const cost = new CostGate();
</script>

<section class="card notice warn" id="studio-impacts">
	<h2>{t('studio.impactTitle')}</h2>
	{#if cost.who}<p class="tick"><CostConfirm gate={cost} {disabled} /></p>{/if}
	<ImpactList
		impacts={design.impacts}
		materials={design.materials}
		{disabled}
		fixBlocked={!cost.ok}
		onfix={(i) => cost.go(() => run('POST', `/impacts/${i.id}/fix`))}
		ondismiss={(i) => run('POST', `/impacts/${i.id}/dismiss`)}
	/>
</section>

<style>
	.tick { margin: 0 0 0.5rem; }
</style>
