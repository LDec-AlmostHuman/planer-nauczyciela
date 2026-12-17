<script lang="ts">
	import { untrack } from 'svelte';
	import { AREAS, CATEGORIES, gLabel, KINDS } from '#lib/grading.ts';
	import { cleanLevels, draftReady, type AssessmentDraft } from '#lib/grading-drafts.ts';
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * Create or edit an assessment: title, date, category, area, kind with its max points or
	 * levels, weight. Kinds that need the school scale (`grade`) are offered only when one exists.
	 */
	let {
		initial,
		editing,
		hasScale,
		busy,
		onsave,
		oncancel
	}: {
		initial: AssessmentDraft;
		editing: boolean;
		hasScale: boolean;
		busy: boolean;
		onsave: (d: AssessmentDraft) => void;
		oncancel: () => void;
	} = $props();

	let draft = $state<AssessmentDraft>(structuredClone(untrack(() => $state.snapshot(initial))) as AssessmentDraft);
	const kinds = $derived(KINDS.filter((k) => k !== 'grade' || hasScale || draft.kind === 'grade'));
	const levelCount = $derived(cleanLevels(draft.levels).length);
	const linked = $derived(!!draft.design_id);

	function submit(e: SubmitEvent) {
		e.preventDefault();
		if (draftReady(draft)) onsave($state.snapshot(draft) as AssessmentDraft);
	}
</script>

<form class="form" onsubmit={submit}>
	<h3>{editing ? t('grading.formEdit') : t('grading.formNew')}</h3>
	<div class="grid">
		<div class="field wide">
			<label for="as-title">{t('grading.fTitle')}</label>
			<input id="as-title" bind:value={draft.title} maxlength="200" required />
		</div>
		<div class="field">
			<label for="as-date">{t('grading.fDate')}</label>
			<input id="as-date" type="date" bind:value={draft.date} required />
		</div>
		<div class="field">
			<label for="as-cat">{t('grading.fCategory')}</label>
			<select id="as-cat" bind:value={draft.category}>
				{#each CATEGORIES as c (c)}<option value={c}>{gLabel('cat', c)}</option>{/each}
			</select>
		</div>
		<div class="field">
			<label for="as-area">{t('grading.fArea')}</label>
			<select id="as-area" bind:value={draft.area}>
				{#each AREAS as a (a)}<option value={a}>{gLabel('area', a)}</option>{/each}
			</select>
		</div>
		<div class="field">
			<label for="as-kind">{t('grading.fKind')}</label>
			<select id="as-kind" bind:value={draft.kind} disabled={linked}>
				{#each kinds as k (k)}<option value={k}>{gLabel('kind', k)}</option>{/each}
			</select>
		</div>
		{#if draft.kind === 'points'}
			<div class="field">
				<label for="as-max">{t('grading.fMaxPoints')}</label>
				<input id="as-max" type="number" min="0.5" max="1000" step="0.5" bind:value={draft.max_points} required disabled={linked} />
			</div>
		{/if}
		<div class="field">
			<label for="as-weight">{t('grading.fWeight')}</label>
			<input id="as-weight" type="number" min="1" max="5" step="1" bind:value={draft.weight} required />
		</div>
	</div>
	{#if draft.kind === 'criterion'}
		<div class="field">
			<label for="as-levels">{t('grading.fLevels')}</label>
			<textarea id="as-levels" bind:value={() => draft.levels.join('\n'), (v) => (draft.levels = v.split('\n'))}></textarea>
			<span class={levelCount < 2 || levelCount > 10 ? 'muted bad' : 'muted'}>{t('grading.fLevelsCount', { n: levelCount })}</span>
		</div>
	{/if}
	{#if linked}<p class="muted">{t('grading.fromQuizNote')}</p>{/if}
	{#if draft.kind !== 'criterion' && !hasScale}<p class="notice warn">{t('grading.errNoScale')}</p>{/if}
	<div class="actions">
		<button type="submit" class="btn" disabled={busy || !draftReady(draft)}>{t('grading.save')}</button>
		<button type="button" class="btn secondary" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
	</div>
</form>

<style>
	.form { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.85rem 1rem; margin-bottom: 1rem; }
	h3 { font-size: 1rem; margin: 0 0 0.6rem; }
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 0 1rem; }
	.wide { grid-column: 1 / -1; }
	.bad { color: var(--danger); }
	.notice { margin-bottom: 0.9rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
