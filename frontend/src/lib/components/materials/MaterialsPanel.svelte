<script lang="ts">
	import { api, ApiError } from '#lib/api.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { failedUnits } from '#lib/programme.ts';
	import type { MaterialsItem, Programme } from '#lib/types.ts';
	import UnitMaterialsCard from './UnitMaterialsCard.svelte';

	/**
	 * Student materials of a programme with ready lessons. `items` is null while loading;
	 * `onprogramme` receives the programme with the queued materials jobs (starts the polling);
	 * `onfail` handles the licence lock (423), other errors are shown in this card.
	 */
	let {
		programme,
		items,
		generating,
		onprogramme,
		onsaved,
		onfail
	}: {
		programme: Programme;
		items: MaterialsItem[] | null;
		generating: boolean;
		onprogramme: (p: Programme) => void;
		onsaved: (m: MaterialsItem) => void;
		onfail: (e: unknown) => void;
	} = $props();

	let busy = $state(false);
	let error = $state('');

	const failed = $derived(failedUnits(programme.jobs, 'materials'));
	const units = $derived(programme.outline?.units ?? []);
	const byUnit = $derived(new Map((items ?? []).map((m) => [m.unit_index, m])));

	function fail(e: unknown) {
		if (e instanceof ApiError && e.status === 423) onfail(e);
		else error = errorText(e);
	}

	/** Queue one materials job per unit; edited units are kept by the backend. */
	async function generate(again: boolean): Promise<boolean> {
		if (again && !confirm(t('materials.confirmRegenerate'))) return false;
		busy = true;
		error = '';
		try {
			onprogramme(await api<Programme>('POST', `/api/programmes/${programme.id}/materials`));
			return true;
		} catch (e) {
			fail(e);
			return false;
		} finally {
			busy = false;
		}
	}
	// Phase 22 (B7): the materials of every dział - with a paid API key, after the tick.
	const cost = new CostGate();

	function saved(m: MaterialsItem) {
		error = '';
		onsaved(m);
	}
</script>

<section class="card">
	<h2>{t('materials.title')}</h2>
	{#if error}
		<div class="notice error">{error}</div>
	{/if}
	{#if generating}
		<p class="muted">{t('materials.generatingNote')}</p>
	{:else if !items}
		<p class="muted">{t('common.loading')}</p>
	{:else}
		{#if failed.length}
			<div class="notice error">{t('materials.failed', { units: failed.join(', ') })}</div>
		{/if}
		{#if items.length === 0}
			<p class="lead">{t('materials.lead')}</p>
			<ul>
				<li>{t('materials.partStudent')}</li>
				<li>{t('materials.partSupport')}</li>
				<li>{t('materials.partKey')}</li>
				<li>{t('materials.partPlan')}</li>
			</ul>
			<div class="actions">
				<CostConfirm gate={cost} disabled={busy} />
				<button type="button" class="btn" disabled={busy || !cost.ok} onclick={() => cost.go(() => generate(false))}>
					{t('materials.generate')}
				</button>
			</div>
		{:else}
			<p class="lead">{t('materials.readyLead')}</p>
			<!-- Phase 16 (the pilot teacher: "Drukujemy je czy wysyłamy na e-mail?"). -->
			<p class="muted">{t('studio.handOutHint')}</p>
			<div class="units">
				{#each units as unit (unit.index)}
					<UnitMaterialsCard programmeId={programme.id} {unit} item={byUnit.get(unit.index)} onsaved={saved} onfail={fail} />
				{/each}
			</div>
			<div class="actions">
				<CostConfirm gate={cost} disabled={busy} />
				<button type="button" class="btn secondary" disabled={busy || !cost.ok} onclick={() => cost.go(() => generate(true))}>
					{t('materials.regenerate')}
				</button>
			</div>
		{/if}
	{/if}
</section>

<style>
	ul { margin: 0 0 1rem; padding-left: 1.25rem; }
	.notice { margin-bottom: 0.75rem; }
	.units { display: grid; gap: 0.5rem; }
	.actions { margin-top: 1rem; display: flex; gap: 0.6rem 0.75rem; flex-wrap: wrap; align-items: center; }
</style>
