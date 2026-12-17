<script lang="ts">
	import { api } from '#lib/api.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Changes } from '#lib/studio-changes.ts';
	import type { Proposal, StudentInput, TweakKind, VersionEntry } from '#lib/studio-types.ts';
	import ProposalChanges from './ProposalChanges.svelte';
	import ProposalEditor from './ProposalEditor.svelte';
	import ProposalView from './ProposalView.svelte';
	import TweakBar from './TweakBar.svelte';
	import VersionHistory from './VersionHistory.svelte';

	/** Step 3 "Propozycja AI": review, quick tweaks, own edits, then approve. Phase 09: history. */
	let {
		designId,
		proposal,
		duration,
		busy,
		run,
		onfail,
		voice = null,
		note = $bindable(''),
		changes = null,
		ontweak
	}: {
		designId: string;
		proposal: Proposal;
		duration: number;
		busy: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
		onfail: (e: unknown) => void;
		/** Phase 11: summary of the students' answers, shown as "Głos uczniów". */
		voice?: StudentInput | null;
		/** Phase 27: "Własna uwaga", kept by the page. */
		note?: string;
		/** Phase 27: what the last change made different. */
		changes?: { note: string; diff: Changes } | null;
		ontweak: (kind: TweakKind, note?: string) => Promise<boolean>;
	} = $props();

	let editing = $state(false);

	async function save(p: Proposal) {
		if (await run('PUT', '/proposal', { proposal: p })) editing = false;
	}

	// Phase 22 (B7): approving starts every material - with a paid key, after the tick.
	const cost = new CostGate();

	function approve() {
		if (confirm(t('studio.confirmApprove'))) cost.go(() => run('POST', '/approve'));
	}
</script>

{#if changes && !editing}
	<ProposalChanges changes={changes.diff} note={changes.note} />
{/if}

<section class="card">
	<div class="head">
		<h2>{t('studio.proposalTitle')}</h2>
		{#if !editing}
			<button type="button" class="btn secondary" onclick={() => (editing = true)} disabled={busy}>{t('studio.editProposal')}</button>
		{/if}
	</div>
	{#if editing}
		<ProposalEditor {proposal} {busy} onsave={save} oncancel={() => (editing = false)} />
	{:else}
		<ProposalView {proposal} {duration} {voice} />
		{#if !STATIC_DEMO}
			<VersionHistory
				title={t('studio.proposalHistory')}
				confirmText={t('studio.confirmRestoreProposal')}
				disabled={busy}
				load={() => api<VersionEntry[]>('GET', `/api/studio/designs/${designId}/proposal/versions`)}
				onrestore={(vid) => run('POST', `/proposal/versions/${vid}/restore`)}
				{onfail}
			/>
		{/if}
	{/if}
</section>

{#if !editing}
	<TweakBar {busy} bind:note {ontweak} />
	<section class="card approve">
		<p class="lead">{t('studio.approveLead')}</p>
		<CostConfirm gate={cost} disabled={busy} />
		<button type="button" class="btn big" onclick={approve} disabled={busy || !cost.ok}>{t('studio.approveProposal')}</button>
	</section>
{/if}

<style>
	.head { display: flex; gap: 0.5rem 1rem; flex-wrap: wrap; align-items: center; justify-content: space-between; margin-bottom: 0.75rem; }
	.head h2 { margin: 0; }
	.approve { display: grid; gap: 0.5rem; justify-items: start; }
	.approve p { margin: 0; }
	.big { font-size: 1.05rem; padding: 0.65rem 1.4rem; }
</style>
