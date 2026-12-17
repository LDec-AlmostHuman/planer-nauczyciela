<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { Threshold } from '#lib/grading-types.ts';

	/** Editable threshold rows of the school scale: from %, grade label, numeric value. */
	let { thresholds = $bindable(), disabled = false }: { thresholds: Threshold[]; disabled?: boolean } = $props();

	function add() {
		const last = thresholds[thresholds.length - 1];
		const from = last ? Math.min(100, (Number(last.from) || 0) + 10) : 0;
		thresholds = [...thresholds, { from, label: '', value: (Number(last?.value) || 0) + 1 }];
	}

	function remove(i: number) {
		thresholds = thresholds.filter((_, j) => j !== i);
	}
</script>

<fieldset>
	<legend>{t('grading.thresholds')}</legend>
	<p class="muted">{t('grading.intervalHint')}</p>
	<div class="rows">
		{#each thresholds as th, i (i)}
			<div class="row" role="group" aria-label={t('grading.rowLabel', { n: i + 1 })}>
				<div class="field">
					<label for="th-{i}-from">{t('grading.colFrom')}</label>
					<input id="th-{i}-from" type="number" min="0" max="100" step="0.1" bind:value={th.from} {disabled} />
				</div>
				<div class="field">
					<label for="th-{i}-label">{t('grading.colLabel')}</label>
					<input id="th-{i}-label" bind:value={th.label} maxlength="40" {disabled} />
				</div>
				<div class="field">
					<label for="th-{i}-value">{t('grading.colGradeValue')}</label>
					<input id="th-{i}-value" type="number" step="0.01" bind:value={th.value} {disabled} />
				</div>
				{#if !disabled}
					<button type="button" class="btn secondary" onclick={() => remove(i)}>{t('grading.removeRow')}</button>
				{/if}
			</div>
		{/each}
	</div>
	{#if !disabled}
		<button type="button" class="btn secondary" onclick={add}>{t('grading.addRow')}</button>
	{/if}
</fieldset>

<style>
	fieldset { border: none; padding: 0; margin: 0 0 0.9rem; min-width: 0; }
	legend { font-weight: 600; padding: 0; margin-bottom: 0.3rem; }
	.rows { display: grid; gap: 0.25rem; margin-bottom: 0.5rem; }
	.row { display: grid; grid-template-columns: 7rem 1fr 9rem auto; gap: 0 0.75rem; align-items: end; }
	.row .btn { margin-bottom: 0.9rem; padding: 0.4rem 0.75rem; }
	@media (max-width: 600px) {
		.row { grid-template-columns: 1fr 1fr; border-bottom: 1px solid var(--border); padding-bottom: 0.5rem; }
		.row .btn { justify-self: start; }
	}
</style>
