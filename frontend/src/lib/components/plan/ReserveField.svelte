<script lang="ts">
	import { untrack } from 'svelte';
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * Phase 10: reserve target of an outline waiting for approval. Saving rescales the outline on
	 * the server (PUT .../reserve answers with the programme), so unsaved unit edits would be lost.
	 * 2026-12-11: `max` comes from the server (`reserve_max`): a plan made from the teacher's hours
	 * may keep more than a quarter of the lessons free.
	 */
	let {
		programmeId,
		reserve,
		max,
		busy,
		dirty,
		run
	}: {
		programmeId: string;
		reserve: number;
		max: number;
		busy: boolean;
		dirty: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
	} = $props();

	let value = $state(untrack(() => reserve));
	const valid = $derived(Number.isInteger(value) && value >= 0 && value <= max);

	function save(e: SubmitEvent) {
		e.preventDefault();
		if (!valid || value === reserve) return;
		if (dirty && !confirm(t('plan.confirmReserveDirty'))) return;
		run('PUT', `/api/programmes/${programmeId}/reserve`, { reserve: value });
	}
</script>

<form onsubmit={save}>
	<div class="field">
		<label for="outline-reserve">{t('plan.reserveLabel')}</label>
		<p class="muted">{t('plan.reserveHelp', { max })}</p>
		<div class="row">
			<input id="outline-reserve" type="number" min="0" {max} step="1" bind:value />
			<button type="submit" class="btn secondary" disabled={busy || !valid || value === reserve}>{t('plan.reserveSave')}</button>
		</div>
		<p class="muted">{t('plan.reserveRescale')}</p>
	</div>
</form>

<style>
	.field p { margin: 0; }
	.row { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center; }
	.row input { max-width: 8rem; }
</style>
