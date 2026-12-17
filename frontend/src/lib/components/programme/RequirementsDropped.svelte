<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { CostGate } from '#lib/cost.svelte.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';

	/**
	 * Phase 25 B6 (2026-12-12; the user: "Drop, offer the map" - "the class page offers 'Przypisz
	 * wymagania z nowej podstawy' (the requirements map on the copied plan)"): a plan moved to the
	 * next school year onto the new primary text has lessons without requirements. The assistant
	 * matches the new text's requirements to the lessons as they are (one job per dział); "Nie
	 * teraz" only hides the offer. Through the cost confirmation, like every AI run.
	 */
	let {
		programmeId,
		failed,
		busy,
		run
	}: {
		programmeId: string;
		/** Działy whose last try failed (the worker shows the offer again). */
		failed: number[];
		busy: boolean;
		run: (method: string, path: string) => Promise<boolean>;
	} = $props();

	const cost = new CostGate();
	const path = $derived(`/api/programmes/${programmeId}/requirements`);
</script>

<section class="notice dropped" aria-labelledby="requirements-dropped-title">
	<h3 id="requirements-dropped-title">{t('programme.requirementsDroppedTitle')}</h3>
	<p>{t('programme.requirementsDroppedText')}</p>
	{#if failed.length}
		<p class="error-line">{t('programme.requirementsDroppedFailed', { units: failed.join(', ') })}</p>
	{/if}
	<CostConfirm gate={cost} disabled={busy} />
	<div class="row">
		<button type="button" class="btn" disabled={busy || !cost.ok} onclick={() => cost.go(() => run('POST', path))}>
			{t('programme.requirementsDroppedRun')}
		</button>
		<button type="button" class="btn secondary" disabled={busy} onclick={() => run('DELETE', path)}>
			{t('programme.requirementsDroppedLater')}
		</button>
	</div>
</section>

<style>
	.dropped { display: grid; gap: 0.5rem; margin-bottom: 1rem; }
	.dropped h3, .dropped p { margin: 0; }
	.error-line { color: var(--danger); }
	.row { display: flex; gap: 0.6rem 0.75rem; flex-wrap: wrap; align-items: center; }
</style>
