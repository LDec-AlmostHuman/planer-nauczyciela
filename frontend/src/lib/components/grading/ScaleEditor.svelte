<script lang="ts">
	import { gLabel, ROUNDINGS, scaleProblems } from '#lib/grading.ts';
	import type { ScaleInput } from '#lib/grading-types.ts';
	import { t } from '#lib/i18n/translations.ts';
	import ScalePreview from './ScalePreview.svelte';
	import TemplatePicker from './TemplatePicker.svelte';
	import ThresholdRows from './ThresholdRows.svelte';

	/**
	 * School scale editor: template to start from, name, rounding, thresholds with a live
	 * continuity check, preview. Saving is disabled while the check finds a problem.
	 */
	let {
		draft = $bindable(),
		templates,
		readonly,
		busy,
		onsave
	}: { draft: ScaleInput; templates: ScaleInput[]; readonly: boolean; busy: boolean; onsave: () => void } = $props();

	const problems = $derived(scaleProblems(draft.name, draft.thresholds));

	function load(tpl: ScaleInput) {
		const filled = draft.thresholds.length > 0 || !!draft.name.trim();
		if (filled && !confirm(t('grading.confirmTemplate'))) return;
		draft = structuredClone($state.snapshot(tpl)) as ScaleInput;
	}

	function submit(e: SubmitEvent) {
		e.preventDefault();
		if (!problems.length) onsave();
	}
</script>

<form onsubmit={submit}>
	{#if !readonly}<TemplatePicker {templates} onload={load} />{/if}
	<div class="grid">
		<div class="field">
			<label for="sc-name">{t('grading.scaleName')}</label>
			<input id="sc-name" bind:value={draft.name} maxlength="100" disabled={readonly} />
		</div>
		<div class="field">
			<label for="sc-round">{t('grading.rounding')}</label>
			<select id="sc-round" bind:value={draft.rounding} disabled={readonly}>
				{#each ROUNDINGS as r (r)}<option value={r}>{gLabel('round', r)}</option>{/each}
			</select>
		</div>
	</div>
	<ThresholdRows bind:thresholds={draft.thresholds} disabled={readonly} />
	{#if problems.length}
		<ul class="notice warn problems">
			{#each problems as p (p)}<li>{t(p)}</li>{/each}
		</ul>
	{:else}
		<p class="notice ok">{t('grading.scaleOk')}</p>
	{/if}
	<h3>{t('grading.preview')}</h3>
	<ScalePreview thresholds={draft.thresholds} rounding={draft.rounding} valid={!problems.length} />
	{#if !readonly}
		<button type="submit" class="btn" disabled={busy || problems.length > 0}>{t('grading.saveScale')}</button>
	{/if}
</form>

<style>
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0 1rem; }
	.problems { margin: 0 0 0.9rem; padding-left: 2rem; }
	h3 { font-size: 1rem; margin: 1rem 0 0.4rem; }
</style>
