<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { ExamplesContent } from '#lib/studio-types.ts';
	import TableField from './TableField.svelte';
	import TextField from './TextField.svelte';

	/** Phase 22 (the pilot teacher's "Przykłady"): each example, then the case study - description, data
	 * (pasted from a spreadsheet) and the questions with their answers for the key. */
	let { content = $bindable() }: { content: ExamplesContent } = $props();
</script>

<TextField bind:value={content.title} id="ex-title" label={t('studio.materialTitle')} />
{#each content.examples as ex, i (i)}
	<fieldset>
		<legend>{t('studio.itemExample', { n: i + 1 })}</legend>
		<TextField bind:value={ex.title} id="ex-{i}-title" label={t('studio.materialTitle')} />
		<TextField bind:value={ex.situation} id="ex-{i}-sit" label={t('studio.exSituation')} area />
		<TextField bind:value={ex.analysis} id="ex-{i}-an" label={t('studio.exAnalysis')} area />
		<TextField bind:value={ex.shows} id="ex-{i}-shows" label={t('studio.exShows')} area />
	</fieldset>
{/each}
<fieldset>
	<legend>{t('studio.caseStudy')}</legend>
	<TextField bind:value={content.case_study.title} id="cs-title" label={t('studio.materialTitle')} />
	<TextField bind:value={content.case_study.description} id="cs-desc" label={t('studio.caseDescription')} area tall />
	<TableField bind:value={() => content.case_study.table ?? [], (v) => (content.case_study.table = v)} id="cs-table" label={t('studio.caseTable')} />
	{#each content.case_study.questions as q, i (i)}
		<div class="item">
			<TextField bind:value={q.text} id="cs-q{i}" label={t('studio.caseQuestionNo', { n: i + 1 })} area />
			<TextField bind:value={q.answer} id="cs-a{i}" label={t('studio.answer')} area />
		</div>
	{/each}
</fieldset>

<style>
	.item { border-top: 1px solid var(--border); padding-top: 0.6rem; }
</style>
