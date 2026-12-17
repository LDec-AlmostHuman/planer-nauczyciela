<script lang="ts">
	import { untrack, type Snippet } from 'svelte';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { inState, type PupilVersion, type VersionsView } from '#lib/versions.ts';
	import { approveVersions, getVersions, prepareVersions } from '#lib/versions-api.ts';
	import VersionRow from './VersionRow.svelte';
	import VersionsChat from './VersionsChat.svelte';

	/**
	 * Phase 23 Stage 3: the pupils' versions of a lesson (A3, "Wersje dla uczniów") or of a homework
	 * (A5) with what the teacher does with them - prepare, look, approve each or all. While one is
	 * being made the list reads itself again. `base` - the API address of the versions; `allowed` -
	 * new ones may be made now (the lesson is shared; the homework has no unsaved changes).
	 */
	let {
		base,
		view = $bindable(),
		allowed,
		preview
	}: { base: string; view: VersionsView; allowed: boolean; preview: Snippet<[PupilVersion]> } = $props();

	const POLL_MS = 4000;
	let busy = $state(false);
	let error = $state('');
	const cost = new CostGate();

	/** A pupil who has begun a homework keeps the tasks they got. */
	const open = $derived(view.pupils.filter((p) => !p.started));
	const working = $derived(inState(view.pupils, 'queued', 'running').length > 0);
	const ready = $derived(inState(open, 'ready').length);
	const missing = $derived(inState(open, 'none', 'failed').length);
	const remake = $derived(inState(open, 'none', 'failed', 'ready', 'approved').length > 0);
	const canMake = $derived(allowed && (view.chat || cost.ok));

	async function run(action: () => Promise<VersionsView>): Promise<boolean> {
		busy = true;
		error = '';
		try {
			view = await action();
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			busy = false;
		}
	}

	function prepare(number: number) {
		const v = view.pupils.find((p) => p.number === number)?.version;
		if (v?.status === 'done' && !confirm(t('versions.againConfirm'))) return;
		cost.go(() => run(() => prepareVersions(base, [number])));
	}

	$effect(() => {
		if (!working) return;
		const timer = setInterval(async () => {
			if (untrack(() => busy)) return;
			try {
				view = await getVersions(base);
			} catch {
				// A missed poll only delays the next state.
			}
		}, POLL_MS);
		return () => clearInterval(timer);
	});
</script>

{#if error}<p class="notice error" role="alert">{error}</p>{/if}
<VersionsChat {base} {view} onlist={(v) => (view = v)} />
<section class="card made">
	<!-- Nothing to press: no empty strip above the list (2026-12-12). -->
	{#if ready || (missing && allowed) || (remake && allowed && !view.chat && cost.who)}
		<div class="actions">
			{#if ready}
				<button type="button" class="btn" disabled={busy} onclick={() => run(() => approveVersions(base, true))}>{t('versions.approveAll', { n: ready })}</button>
			{/if}
			{#if missing && allowed}
				<button type="button" class="btn secondary" disabled={busy || !canMake} onclick={() => cost.go(() => run(() => prepareVersions(base)))}>
					{t('versions.prepareMissing', { n: missing })}
				</button>
			{/if}
			{#if remake && allowed && !view.chat}<CostConfirm gate={cost} disabled={busy} />{/if}
		</div>
	{/if}
	<ul>
		{#each view.pupils as p (p.number)}
			<VersionRow
				pupil={p}
				{busy}
				{canMake}
				{preview}
				onapprove={(n, on) => run(() => approveVersions(base, on, [n]))}
				onprepare={prepare}
			/>
		{/each}
	</ul>
</section>

<style>
	.made { display: grid; gap: 0.75rem; }
	.actions { display: flex; gap: 0.6rem; flex-wrap: wrap; align-items: center; }
	ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.6rem; }
</style>
