<script lang="ts">
	import { onMount } from 'svelte';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { features, loadFeatures } from '#lib/features.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import { isGenerated } from '#lib/studio-kinds.ts';
	import { packChoices } from '#lib/studio-media.ts';
	import type { MaterialKind } from '#lib/studio-types.ts';

	/**
	 * Phase 27 (the pilot teacher's test 3): a material that was not in the pack can join it after the proposal
	 * is approved; the checks, the answer key and the final package then count it in.
	 */
	let {
		scope,
		missing,
		disabled,
		run,
		onadded
	}: {
		scope: MaterialKind[];
		/** Materials of the pack that are not there and are not being made. */
		missing: MaterialKind[];
		disabled: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
		onadded: (kind: MaterialKind) => void;
	} = $props();

	onMount(() => {
		loadFeatures();
	});
	const choices = $derived(packChoices(features.multimedia).filter((k) => isGenerated(k) && !scope.includes(k)));
	let chosen = $state<MaterialKind | ''>('');
	const cost = new CostGate();

	async function add() {
		const kind = chosen;
		if (!kind) return;
		if (await cost.go(() => run('POST', `/materials/${kind}/regenerate`))) {
			chosen = '';
			onadded(kind);
		}
	}
</script>

{#if missing.length || choices.length}
	<div class="more">
		<CostConfirm gate={cost} {disabled} />
		{#if missing.length}
			<button type="button" class="btn" disabled={disabled || !cost.ok} onclick={() => cost.go(() => run('POST', '/missing'))}>
				{t('studio.makeMissing', { n: missing.length })}
			</button>
		{/if}
		{#if choices.length}
			<span class="add">
				<select aria-label={t('studio.addMaterialLabel')} bind:value={chosen} {disabled}>
					<option value="">{t('studio.addMaterialLabel')}</option>
					{#each choices as k (k)}<option value={k}>{label('kind', k)}</option>{/each}
				</select>
				<button type="button" class="btn secondary" disabled={disabled || !chosen || !cost.ok} onclick={add}>{t('studio.addMaterial')}</button>
			</span>
		{/if}
	</div>
{/if}

<style>
	.more { display: flex; flex-wrap: wrap; gap: 0.5rem 0.75rem; align-items: center; margin-bottom: 1rem; }
	.add { display: flex; flex-wrap: wrap; gap: 0.4rem; align-items: center; }
	select { font: inherit; color: var(--text); background: var(--surface); border: 1px solid var(--border); border-radius: 8px; padding: 0.4rem 0.6rem; max-width: 100%; }
</style>
