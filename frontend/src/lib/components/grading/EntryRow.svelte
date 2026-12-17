<script lang="ts">
	import { COMMENT_MAX, fmtNum, gLabel, STATES } from '#lib/grading.ts';
	import { valueMissing, type EntryDraft } from '#lib/grading-drafts.ts';
	import type { Assessment, Scale } from '#lib/grading-types.ts';
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * One student in the entry grid: state, the value input of the assessment's kind (only in the
	 * `value` state - missing data is a state, never 0), comment, and the computed result.
	 * A table row on wide screens, a stacked card on phones (labels shown there).
	 */
	let {
		row = $bindable(),
		name,
		assessment,
		scale,
		readonly
	}: { row: EntryDraft; name: string; assessment: Assessment; scale: Scale | null; readonly: boolean } = $props();

	const id = $derived(`en-${row.student_id}`);
	const missing = $derived(valueMissing(assessment, row));
	const levels = $derived(assessment.levels ?? []);
	const result = $derived.by(() => {
		if (row.entryState !== 'value') return gLabel('state', row.entryState);
		const parts = [row.percent != null ? `${fmtNum(row.percent)}%` : '', row.result ?? ''].filter(Boolean);
		return parts.length ? parts.join(' - ') : t('grading.resultNone');
	});
</script>

<div class="row" role="row">
	<div class="cell name" role="cell">{name}</div>
	<div class="cell" role="cell">
		<label class="mlabel" for="{id}-state">{t('grading.colState')}</label>
		<select id="{id}-state" bind:value={row.entryState} disabled={readonly} aria-label={t('grading.colState')}>
			{#each STATES as s (s)}<option value={s}>{gLabel('state', s)}</option>{/each}
		</select>
	</div>
	<div class="cell" role="cell">
		{#if row.entryState === 'value'}
			<label class="mlabel" for="{id}-value">{t('grading.colValue')}</label>
			{#if assessment.kind === 'points'}
				<input
					id="{id}-value"
					type="number"
					min="0"
					max={assessment.max_points ?? undefined}
					step="0.5"
					bind:value={row.points}
					disabled={readonly}
					aria-label={t('grading.points', { max: fmtNum(assessment.max_points ?? 0) })}
				/>
			{:else if assessment.kind === 'criterion'}
				<select id="{id}-value" bind:value={row.level} disabled={readonly} aria-label={t('grading.level')}>
					<option value={null}>{t('grading.choose')}</option>
					{#each levels as text, i (i)}<option value={i + 1}>{i + 1}. {text}</option>{/each}
				</select>
			{:else}
				<select id="{id}-value" bind:value={row.grade} disabled={readonly || !scale} aria-label={t('grading.grade')}>
					<option value="">{t('grading.choose')}</option>
					{#each scale?.thresholds ?? [] as th, i (i)}<option value={th.label}>{th.label}</option>{/each}
				</select>
			{/if}
			{#if missing && !readonly}<span class="bad">{t('grading.valueMissing')}</span>{/if}
		{/if}
	</div>
	<div class="cell" role="cell">
		<label class="mlabel" for="{id}-comment">{t('grading.colComment')}</label>
		<input id="{id}-comment" bind:value={row.comment} maxlength={COMMENT_MAX} disabled={readonly} aria-label={t('grading.comment')} />
	</div>
	<div class="cell result" role="cell">
		<span class="mlabel">{t('grading.colResult')}</span>
		<span>{result}</span>
	</div>
</div>

<style>
	.row { display: contents; }
	.cell { padding: 0.45rem 0; border-bottom: 1px solid var(--border); min-width: 0; display: grid; gap: 0.2rem; align-content: center; }
	.name { font-weight: 550; overflow-wrap: anywhere; }
	input, select {
		font: inherit; color: var(--text); background: var(--surface); width: 100%; min-width: 0;
		border: 1px solid var(--border); border-radius: 8px; padding: 0.35rem 0.5rem;
	}
	.mlabel { display: none; font-size: 0.85rem; color: var(--muted); }
	.bad { color: var(--danger); font-size: 0.85rem; }
	.result { overflow-wrap: anywhere; }
	@media (max-width: 600px) {
		.row { display: grid; gap: 0.4rem; border: 1px solid var(--border); border-radius: var(--radius); padding: 0.75rem; margin-bottom: 0.6rem; }
		.cell { border-bottom: none; padding: 0; }
		.mlabel { display: block; }
	}
</style>
