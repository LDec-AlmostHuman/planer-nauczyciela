<script lang="ts">
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import type { Round, RoundInput, RoundQuestion } from '#lib/studio-types.ts';
	import RoundEditor from './RoundEditor.svelte';
	import RoundPropose from './RoundPropose.svelte';
	import RoundShare from './RoundShare.svelte';
	import RoundSummary from './RoundSummary.svelte';

	/**
	 * Design page in status `collecting` (Phase 11, CR-04): share the anonymous link, watch the
	 * live summary, moderate questions, edit before the first answer, close, ask for a proposal.
	 * The page refreshes the design every few seconds; every change goes through `run`. The static
	 * demo shows the round read-only.
	 */
	let {
		designId,
		round,
		busy,
		run
	}: {
		designId: string;
		round: Round;
		busy: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
	} = $props();

	let editing = $state(false);
	const canEdit = $derived(!STATIC_DEMO && !round.closed && round.responses === 0);

	// An answer arrived (or the round closed) while the editor was open: editing is no longer allowed.
	$effect(() => {
		if (!canEdit) editing = false;
	});

	async function save(body: RoundInput) {
		if (await run('PUT', '/round', body)) editing = false;
	}

	function toggle(q: RoundQuestion) {
		run('PUT', `/round/responses/${q.id}`, { hidden: !q.hidden });
	}
</script>

<section class="card round">
	<div class="head">
		<h2>{t('round.collectingTitle')}</h2>
		{#if canEdit && !editing}
			<button type="button" class="btn secondary" onclick={() => (editing = true)} disabled={busy}>{t('round.edit')}</button>
		{/if}
	</div>
	<p class="question">{round.question}</p>
	<p class="meta">
		<span class="badge">{t('round.responses', { n: round.responses })}</span>
		{#if round.closed}
			<span class="muted">{t('round.closed')}</span>
		{:else}
			<span class="muted">{t('round.closesAt', { at: fmtStamp(round.closes_at) })}</span>
		{/if}
	</p>
	{#if editing}
		<RoundEditor {round} {busy} onsave={save} oncancel={() => (editing = false)} />
	{:else}
		{#if !round.closed}<RoundShare {designId} {round} />{/if}
		{#if !STATIC_DEMO && round.responses > 0 && !round.closed}
			<p class="muted">{t('round.editLocked')}</p>
		{/if}
	{/if}
</section>

<section class="card">
	<RoundSummary {round} {busy} readonly={STATIC_DEMO} ontoggle={toggle} />
	{#if !round.closed}<p class="muted live">{t('round.liveHint')}</p>{/if}
</section>

{#if !STATIC_DEMO}
	<RoundPropose
		{round}
		{busy}
		onclose={() => run('POST', '/round/close')}
		onpropose={(variants) => run('POST', '/round/propose', { variants })}
	/>
{/if}

<style>
	.round { display: grid; gap: 0.6rem; }
	.round p { margin: 0; }
	.head { display: flex; gap: 0.5rem 1rem; flex-wrap: wrap; align-items: center; justify-content: space-between; }
	.head h2 { margin: 0; }
	.question { font-weight: 600; overflow-wrap: anywhere; }
	.meta { display: flex; gap: 0.5rem 1rem; flex-wrap: wrap; align-items: center; }
	.live { margin: 0.75rem 0 0; }
</style>
