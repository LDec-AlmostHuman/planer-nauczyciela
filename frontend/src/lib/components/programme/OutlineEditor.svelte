<script lang="ts">
	import { untrack } from 'svelte';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { fromDraft, toDraft, type UnitDraft } from '#lib/programme.ts';
	import type { Programme } from '#lib/types.ts';
	import ReserveField from '../plan/ReserveField.svelte';
	import UnitEditor from './UnitEditor.svelte';

	type Run = (method: string, path: string, body?: unknown) => Promise<boolean>;
	let {
		programme,
		busy,
		run,
		onregenerate
	}: { programme: Programme; busy: boolean; run: Run; onregenerate: () => Promise<boolean> } = $props();

	// The parent re-mounts this editor whenever the programme is saved, so a private copy is enough.
	const initialUnits = untrack(() => programme.outline?.units ?? []);
	let drafts = $state<UnitDraft[]>(initialUnits.map(toDraft));
	const original = JSON.stringify(initialUnits.map((u) => fromDraft(toDraft(u))));

	const units = $derived(drafts.map(fromDraft));
	const dirty = $derived(JSON.stringify(units) !== original);
	const sum = $derived(units.reduce((s, u) => s + u.lessons, 0));
	// Phase 10: the units sum to the calendar lessons minus the reserve target.
	const reserve = $derived(programme.reserve ?? 0);
	const target = $derived(programme.total_slots - reserve);
	const mismatch = $derived(sum !== target);

	const save = () => run('PUT', `/api/programmes/${programme.id}/outline`, { units });

	async function approve(): Promise<boolean> {
		if (dirty && !(await save())) return false;
		return run('POST', `/api/programmes/${programme.id}/approve`);
	}
	// Phase 22 (B7): approving writes the lessons, "Wygeneruj ponownie" a new outline - with a paid
	// API key, after the tick ("Zapisz" is free).
	const cost = new CostGate();
</script>

<h2>{t('programme.outlineTitle')}</h2>
<p class="lead">{t('programme.outlineLead')}</p>
{#if programme.outline?.summary}
	<p>{programme.outline.summary}</p>
{/if}

<div class="units">
	{#each drafts as d, i (d.unit.index)}
		<UnitEditor bind:draft={drafts[i]} />
	{/each}
</div>

<p>{t(programme.dated === false ? 'plan.targetUndated' : 'plan.target', { target, slots: programme.total_slots, reserve })}</p>
{#if mismatch}
	<div class="notice error">
		{t('programme.sumMismatch', { sum, total: target, diff: sum - target })}
	</div>
{:else}
	<p class="muted">{t('programme.sum', { sum, total: target })}</p>
{/if}
<ReserveField
	programmeId={programme.id}
	{reserve}
	max={programme.reserve_max ?? Math.floor(programme.total_slots / 4)}
	{busy}
	{dirty}
	{run}
/>
{#if dirty}
	<p class="muted">{t('programme.unsaved')}</p>
{/if}

<div class="actions">
	<CostConfirm gate={cost} disabled={busy} />
	<button type="button" class="btn" onclick={() => cost.go(approve)} disabled={busy || mismatch || !cost.ok}>{t('programme.approve')}</button>
	<button type="button" class="btn secondary" onclick={save} disabled={busy || !dirty}>{t('programme.save')}</button>
	<button type="button" class="btn secondary" onclick={() => cost.go(onregenerate)} disabled={busy || !cost.ok}>{t('programme.regenerate')}</button>
</div>

<style>
	.units { display: grid; gap: 0.75rem; margin-bottom: 1rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center; margin-top: 1rem; }
</style>
