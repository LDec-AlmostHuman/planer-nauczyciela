<script lang="ts">
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { label, TWEAKS } from '#lib/studio.ts';
	import type { TweakKind } from '#lib/studio-types.ts';

	/** Quick tweaks of the proposal; each one asks the assistant for a new version. */
	let {
		busy,
		note = $bindable(''),
		ontweak
	}: {
		busy: boolean;
		/** Phase 27: the teacher's note lives on the page, so a change that failed does not lose it. */
		note?: string;
		ontweak: (kind: TweakKind, note?: string) => Promise<boolean>;
	} = $props();

	// Phase 22 (B7): each tweak is a new paid version with an API key - one tick per tweak.
	const cost = new CostGate();

	async function custom(e: SubmitEvent) {
		e.preventDefault();
		if (!note.trim() || !cost.ok) return;
		await cost.go(() => ontweak('custom', note.trim()));
	}
</script>

<section class="card">
	<h2>{t('studio.tweakTitle')}</h2>
	{#if cost.who}<p class="tick"><CostConfirm gate={cost} disabled={busy} /></p>{/if}
	<div class="row">
		{#each TWEAKS as k (k)}
			<button type="button" class="btn secondary" onclick={() => cost.go(() => ontweak(k))} disabled={busy || !cost.ok}>
				{label('tweak', k)}
			</button>
		{/each}
	</div>
	<form class="own" onsubmit={custom}>
		<div class="field">
			<label for="tweak-note">{t('studio.tweakOwn')}</label>
			<input id="tweak-note" bind:value={note} maxlength="1000" placeholder={t('studio.tweakOwnPlaceholder')} />
		</div>
		<button type="submit" class="btn secondary" disabled={busy || !note.trim() || !cost.ok}>{t('studio.tweakSend')}</button>
	</form>
</section>

<style>
	.tick { margin: 0 0 0.6rem; }
	.row { display: flex; flex-wrap: wrap; gap: 0.5rem; margin-bottom: 0.9rem; }
	.own { display: flex; flex-wrap: wrap; gap: 0 0.75rem; align-items: flex-end; }
	.own .field { flex: 1 1 240px; }
	.own .btn { margin-bottom: 0.9rem; }
</style>
