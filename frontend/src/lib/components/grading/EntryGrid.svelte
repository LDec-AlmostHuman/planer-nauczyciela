<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import { entryDrafts, toEntries, valueMissing, type EntryDraft } from '#lib/grading-drafts.ts';
	import type { Assessment, Scale } from '#lib/grading-types.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Student } from '#lib/roster-types.ts';
	import EntryRow from './EntryRow.svelte';

	/**
	 * Entries of one assessment: a row per student. Saving answers with the assessment and the
	 * computed percent and result of each entry, shown in the rows.
	 */
	let {
		assessment,
		students,
		scale,
		readonly,
		onsaved,
		onclose,
		onfail
	}: {
		assessment: Assessment;
		students: Student[];
		scale: Scale | null;
		readonly: boolean;
		onsaved: (a: Assessment) => void;
		onclose: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	let rows = $state<EntryDraft[]>(untrack(() => entryDrafts(assessment, students)));
	let busy = $state(false);
	let saved = $state(false);
	const names = $derived(new Map(students.map((s) => [s.id, s.name])));
	const incomplete = $derived(rows.some((r) => valueMissing(assessment, r)));

	async function save() {
		busy = true;
		saved = false;
		try {
			const body = { entries: toEntries(assessment, $state.snapshot(rows) as EntryDraft[]) };
			const updated = await api<Assessment>('PUT', `/api/assessments/${assessment.id}/entries`, body);
			rows = entryDrafts(updated, students);
			saved = true;
			onsaved(updated);
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}
</script>

<section class="entries">
	<div class="head">
		<h3>{t('grading.gridTitle', { title: assessment.title })}</h3>
		<button type="button" class="btn secondary" onclick={onclose}>{t('grading.close')}</button>
	</div>
	{#if assessment.kind === 'grade' && !scale}<p class="notice warn">{t('grading.needScale')}</p>{/if}
	<div class="grid" role="table" aria-label={t('grading.gridTitle', { title: assessment.title })}>
		<div class="hrow" role="row">
			<span role="columnheader">{t('grading.colStudent')}</span>
			<span role="columnheader">{t('grading.colState')}</span>
			<span role="columnheader">{t('grading.colValue')}</span>
			<span role="columnheader">{t('grading.colComment')}</span>
			<span role="columnheader">{t('grading.colResult')}</span>
		</div>
		{#each rows as row, i (row.student_id)}
			<EntryRow bind:row={rows[i]} name={names.get(row.student_id) ?? ''} {assessment} {scale} {readonly} />
		{/each}
	</div>
	{#if !readonly}
		<div class="actions">
			<button type="button" class="btn" onclick={save} disabled={busy || incomplete}>{t('grading.saveEntries')}</button>
			{#if saved}<span class="notice ok">{t('grading.entriesSaved')}</span>{/if}
		</div>
	{/if}
</section>

<style>
	.entries { border-top: 1px solid var(--border); margin-top: 1rem; padding-top: 1rem; }
	.head { display: flex; justify-content: space-between; align-items: center; gap: 0.75rem; flex-wrap: wrap; margin-bottom: 0.5rem; }
	h3 { font-size: 1rem; margin: 0; }
	.head .btn { padding: 0.3rem 0.8rem; font-size: 0.9rem; }
	.grid { display: grid; grid-template-columns: minmax(8rem, 1.3fr) minmax(9rem, 1fr) minmax(8rem, 1fr) minmax(8rem, 1.2fr) minmax(6rem, 0.9fr); gap: 0 0.75rem; margin-bottom: 1rem; }
	.hrow { display: contents; }
	.hrow span { font-size: 0.85rem; color: var(--muted); padding-bottom: 0.3rem; border-bottom: 1px solid var(--border); }
	.notice { margin-bottom: 0.75rem; }
	.actions { display: flex; gap: 0.75rem; align-items: center; flex-wrap: wrap; }
	.actions .notice { margin: 0; padding: 0.4rem 0.8rem; }
	@media (max-width: 600px) {
		.grid { display: block; }
		.hrow { display: none; }
	}
</style>
