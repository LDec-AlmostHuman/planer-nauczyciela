<script lang="ts">
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Round } from '#lib/studio-types.ts';

	/**
	 * Last step of the round (Phase 11): stop collecting, or ask for the proposal - one lesson or
	 * three alternatives. Proposing closes the round; only the summary goes to the assistant.
	 */
	let {
		round,
		busy,
		onclose,
		onpropose
	}: { round: Round; busy: boolean; onclose: () => void; onpropose: (variants: 1 | 3) => Promise<boolean> } = $props();

	let variants = $state<1 | 3>(1);
	// Phase 22 (B7): the proposal from the pupils' answers - with a paid key, after the tick.
	const cost = new CostGate();

	function close() {
		if (confirm(t('round.confirmClose'))) onclose();
	}

	function propose(e: SubmitEvent) {
		e.preventDefault();
		const text = round.responses ? t('round.confirmPropose') : t('round.confirmProposeEmpty');
		if (cost.ok && confirm(text)) cost.go(() => onpropose(variants));
	}
</script>

<form class="card propose" onsubmit={propose}>
	<h2>{t('round.proposeTitle')}</h2>
	<p class="muted">{t('round.proposeLead')}</p>
	<fieldset>
		<legend>{t('round.variantsLabel')}</legend>
		<label class="check">
			<input type="radio" name="round-variants" value={1} bind:group={variants} />
			{t('round.variantsOne')}
		</label>
		<label class="check">
			<input type="radio" name="round-variants" value={3} bind:group={variants} />
			{t('round.variantsThree')}
		</label>
	</fieldset>
	<div class="actions">
		<CostConfirm gate={cost} disabled={busy} />
		<button type="submit" class="btn" disabled={busy || !cost.ok}>{t('round.propose')}</button>
		{#if !round.closed}
			<button type="button" class="btn secondary" onclick={close} disabled={busy}>{t('round.close')}</button>
		{/if}
	</div>
</form>

<style>
	.propose { display: grid; gap: 0.5rem; }
	.propose h2, .propose p { margin: 0; }
	fieldset { border: none; padding: 0; margin: 0; min-width: 0; display: grid; gap: 0.35rem; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.check { display: flex; gap: 0.5rem; align-items: center; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center; margin-top: 0.5rem; }
</style>
