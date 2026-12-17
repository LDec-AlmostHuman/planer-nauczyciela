<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import VersionsLink from '#lib/components/versions/VersionsLink.svelte';
	import VersionsOffer from '#lib/components/versions/VersionsOffer.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { errorText } from '#lib/errors.ts';
	import { features, loadFeatures } from '#lib/features.svelte.ts';
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import type { ShareView } from '#lib/pupil-class-types.ts';
	import type { Design } from '#lib/studio-types.ts';

	/**
	 * Phase 23 Stage 1 (the pilot teacher's prototype: "Udostępnij uczniom", the status "W module ucznia"): a
	 * final pack of a class shared with its pupils - what they see is kept as shared until
	 * "Zaktualizuj"; "Cofnij udostępnienie" hides it at once. Pupils get the pupils' materials
	 * only (no scenario, key, quiz or test; no answers or slide notes - removed on the server).
	 * Behind `pupil_module`; a lesson without a class can only be downloaded.
	 * Phase 23 Stage 3 (A3): sharing also makes the versions of the pupils with ticked needs.
	 */
	let { design }: { design: Design } = $props();

	let share = $state<ShareView | null>(null);
	let busy = $state(false);
	let error = $state('');
	const cost = new CostGate();

	/** Pupils whose versions sharing makes now. */
	const forPupils = $derived(share?.versions?.pupils ?? 0);

	async function run(method: 'GET' | 'POST' | 'DELETE') {
		busy = true;
		error = '';
		try {
			const body = method === 'POST' ? { versions: design.via_chat || cost.ok } : undefined;
			share = await api<ShareView>(method, `/api/studio/designs/${design.id}/share`, body);
			if (method === 'POST') cost.ticked = false;
		} catch (e) {
			if (method !== 'GET') error = errorText(e);
		} finally {
			busy = false;
		}
	}

	onMount(() => {
		loadFeatures();
	});

	// The pack's state decides whether it can be shared and whether pupils see an older version.
	$effect(() => {
		void design.final_at;
		void design.updated_at;
		void design.materials.map((m) => m.approved);
		if (features.pupil_module && design.class_id) run('GET');
	});

	const opens = (n: number) =>
		n === 0 ? t('pupils.opensNone') : n === 1 ? t('pupils.opensOne') : t('pupils.opensMany', { n });
</script>

{#if features.pupil_module && design.class_id && share && (share.ready || share.shared_at)}
	<div class="share" id="studio-share">
		<h3>{t('pupils.shareTitle')}</h3>
		{#if error}<p class="notice error" role="alert">{error}</p>{/if}
		{#if !share.shared_at}
			<p class="muted">{t('pupils.shareLead')}</p>
			<VersionsOffer pupils={forPupils} gate={cost} free={design.via_chat} disabled={busy} />
			<div class="actions">
				<button type="button" class="btn" disabled={busy || !share.ready} onclick={() => run('POST')}>{t('pupils.share')}</button>
			</div>
		{:else}
			<p>
				<strong>{t('pupils.sharedAt', { date: fmtStamp(share.shared_at) })}</strong>
				<span class="muted">· {opens(share.opens)}</span>
			</p>
			{#if share.changed}
				<p class="notice warn">{t('pupils.changed')}{share.ready ? '' : ` ${t('pupils.errNotReady')}`}</p>
				{#if share.ready}<VersionsOffer pupils={forPupils} gate={cost} free={design.via_chat} disabled={busy} />{/if}
			{:else if share.versions}
				<VersionsLink counts={share.versions} design={design.id} />
			{/if}
			<div class="actions">
				{#if share.changed}
					<button type="button" class="btn" disabled={busy || !share.ready} onclick={() => run('POST')}>{t('pupils.update')}</button>
				{/if}
				{#if share.code}
					<a class="btn secondary" href={to(`/klasa/${share.code}/${design.id}?podglad`)} target="_blank" rel="noopener">{t('pupils.view')}</a>
				{/if}
				<button
					type="button"
					class="btn secondary"
					disabled={busy}
					onclick={() => confirm(t('pupils.unshareConfirm')) && run('DELETE')}>{t('pupils.unshare')}</button
				>
			</div>
		{/if}
		{#if !share.code}
			<p class="muted">
				{t('pupils.shareNeedsCode')}
				<a href={to(`/classes/${design.class_id}`)}>{t('pupils.classPage')}</a>
			</p>
		{/if}
	</div>
{/if}

<style>
	.share { display: grid; gap: 0.4rem; margin-top: 0.5rem; padding-top: 0.75rem; border-top: 1px solid var(--border); }
	h3 { margin: 0; font-size: 1rem; }
	p { margin: 0; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
