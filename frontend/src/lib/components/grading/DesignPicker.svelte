<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { t, fmtStamp } from '#lib/i18n/translations.ts';
	import type { DesignSummary } from '#lib/studio-types.ts';

	/**
	 * "Z kartkówki ze studia": the teacher's finished studio lessons of this class whose pack has a
	 * quiz. Picking one asks the backend to create the assessment (max points = one group's points).
	 */
	let {
		classId,
		busy,
		onpick,
		oncancel,
		onfail
	}: {
		classId: string;
		busy: boolean;
		onpick: (designId: string) => void;
		oncancel: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	let designs = $state<DesignSummary[] | null>(null);

	const hasQuiz = (d: DesignSummary) => (d.proposal?.pack_scope.length ? d.proposal.pack_scope : d.settings.pack_scope).includes('quiz');

	onMount(async () => {
		try {
			const all = await api<DesignSummary[]>('GET', '/api/studio/designs');
			designs = all.filter((d) => d.class_id === classId && d.status === 'materials_ready' && hasQuiz(d));
		} catch (e) {
			designs = [];
			onfail(e);
		}
	});
</script>

<section class="pick">
	<h3>{t('grading.designsTitle')}</h3>
	{#if !designs}
		<p class="muted">{t('common.loading')}</p>
	{:else if !designs.length}
		<p class="muted">{t('grading.designsEmpty')}</p>
	{:else}
		<ul class="list">
			{#each designs as d (d.id)}
				<li>
					<span>{d.proposal?.title ?? d.topic} <span class="muted">{fmtStamp(d.updated_at)}</span></span>
					<button type="button" class="btn secondary" onclick={() => onpick(d.id)} disabled={busy}>{t('grading.designsUse')}</button>
				</li>
			{/each}
		</ul>
	{/if}
	<button type="button" class="btn secondary" onclick={oncancel}>{t('common.cancel')}</button>
</section>

<style>
	.pick { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.85rem 1rem; margin-bottom: 1rem; }
	h3 { font-size: 1rem; margin: 0 0 0.4rem; }
	.list { margin-bottom: 0.75rem; }
	.list li { align-items: center; }
	.list .btn { padding: 0.3rem 0.8rem; font-size: 0.9rem; }
</style>
