<script lang="ts">
	import { api } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { fmtDate, fmtStamp, t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { lessonAnchor } from '#lib/plan.svelte.ts';
	import type { CurriculumUpdate } from '#lib/types.ts';
	import CurriculumDiff from './CurriculumDiff.svelte';

	/** Phase 10: one pending podstawa update of a class - document, diff, affected lessons, decision. */
	let {
		update,
		ondone,
		onfail
	}: { update: CurriculumUpdate; ondone: (id: string) => void; onfail: (e: unknown) => void } = $props();

	let busy = $state(false);
	const doc = $derived(update.document);

	async function decide(action: 'approve' | 'dismiss') {
		const key = action === 'approve' ? 'curriculum.confirmApprove' : 'curriculum.confirmDismiss';
		if (!confirm(t(key, { name: update.class_name }))) return;
		busy = true;
		try {
			await api('POST', `/api/curriculum/updates/${update.id}/${action}`);
			ondone(update.id);
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}
</script>

<article class="card">
	<h2><a href={to(`/classes/${update.class_id}`)}>{t('curriculum.classLabel', { name: update.class_name })}</a></h2>
	<p><strong>{t('curriculum.document', { title: doc.title, version: doc.version })}</strong></p>
	<p class="muted">
		{t('curriculum.published', { date: fmtDate(doc.published) })}
		{#if doc.source_url}
			- <a href={doc.source_url} target="_blank" rel="noopener noreferrer">{t('curriculum.source')}</a>
		{/if}
	</p>
	<p class="muted">{t('curriculum.received', { date: fmtStamp(update.created_at) })}</p>

	<CurriculumDiff diff={update.diff} />

	<h3>{t('curriculum.affectedTitle')}</h3>
	{#if update.affected.length}
		<ul class="list">
			{#each update.affected as a (a.seq)}
				<li>
					<a href={to(`/classes/${update.class_id}#${lessonAnchor(a.seq)}`)}>
						{t('curriculum.affectedLesson', { n: a.seq, topic: a.topic })}
					</a>
					<span class="codes">
						{#each a.codes as c (c)}<span class="code">{c}</span>{/each}
					</span>
				</li>
			{/each}
		</ul>
	{:else}
		<p class="muted">{t('curriculum.affectedNone')}</p>
	{/if}

	{#if !STATIC_DEMO}
		<p class="muted">{t('curriculum.approveHint')}</p>
		<div class="actions">
			<button type="button" class="btn" onclick={() => decide('approve')} disabled={busy}>{t('curriculum.approve')}</button>
			<button type="button" class="btn secondary" onclick={() => decide('dismiss')} disabled={busy}>
				{t('curriculum.dismiss')}
			</button>
		</div>
	{/if}
</article>

<style>
	p { margin: 0 0 0.35rem; }
	h3 { font-size: 1rem; margin: 0.75rem 0 0.35rem; }
	.list li { align-items: baseline; overflow-wrap: anywhere; }
	.list li > a { flex: 1 1 14rem; min-width: 0; }
	.codes { display: flex; flex-wrap: wrap; gap: 0.3rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; margin-top: 0.5rem; }
</style>
