<script lang="ts">
	import { fmtNum, lookup, parseNum } from '#lib/grading.ts';
	import type { Rounding, Threshold } from '#lib/grading-types.ts';
	import { t } from '#lib/i18n/translations.ts';

	/** Live preview of the scale: a percentage, rounded by the rule, looked up in the thresholds. */
	let { thresholds, rounding, valid }: { thresholds: Threshold[]; rounding: Rounding; valid: boolean } = $props();

	let text = $state(fmtNum(44.7));
	const percent = $derived(parseNum(text));
	const hit = $derived(valid && percent != null ? lookup(thresholds, percent, rounding) : null);
</script>

<div class="preview">
	<div class="field">
		<label for="sc-preview">{t('grading.previewInput')}</label>
		<input id="sc-preview" inputmode="decimal" bind:value={text} />
	</div>
	{#if percent != null && valid}
		<p class="out">
			{t('grading.previewOut', { p: fmtNum(percent), label: hit ? hit.label : t('grading.previewNone') })}
		</p>
	{/if}
</div>

<style>
	.preview { display: flex; flex-wrap: wrap; gap: 0 1rem; align-items: end; }
	.preview .field { flex: 0 1 12rem; }
	.out { font-weight: 600; margin-bottom: 1.4rem; }
</style>
