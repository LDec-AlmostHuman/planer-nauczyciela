<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import type { ExitTicketContent } from '#lib/studio-types.ts';
	import LinesField from './LinesField.svelte';
	import TextField from './TextField.svelte';

	/** Phase 21: the exit ticket - 2-4 prompts; scale and choice prompts have options. Phase 22
	 * (the pilot teacher's "Powtórka"): the checklist and the check question, which can be added or removed. */
	let { content = $bindable() }: { content: ExitTicketContent } = $props();
	const KINDS = ['open', 'scale', 'choice'] as const;

	function addCheck() {
		content.check = { text: '', options: ['', '', ''], answer: '', hint: '', feedback: '' };
	}
</script>

<TextField bind:value={content.title} id="et-title" label={t('studio.materialTitle')} />
{#each content.prompts as p, i (i)}
	<fieldset>
		<legend>{t('studio.itemPrompt', { n: i + 1 })}</legend>
		<TextField bind:value={p.text} id="et-{i}-text" label={t('studio.itemPrompt', { n: i + 1 })} area />
		<div class="field">
			<label for="et-{i}-kind">{t('studio.promptKind')}</label>
			<select id="et-{i}-kind" bind:value={p.kind}>
				{#each KINDS as k (k)}<option value={k}>{label('pkind', k)}</option>{/each}
			</select>
		</div>
		{#if p.kind === 'scale' || p.kind === 'choice'}
			<LinesField bind:value={p.options} id="et-{i}-opt" label={t('studio.optionsEdit')} />
		{/if}
	</fieldset>
{/each}
<fieldset>
	<legend>{t('studio.exitReviewTitle')}</legend>
	<LinesField bind:value={content.checklist} id="et-checklist" label={t('studio.checklistEdit')} />
	{#if content.check}
		<TextField bind:value={content.check.text} id="et-cq" label={t('studio.checkQuestion')} area />
		<LinesField bind:value={content.check.options} id="et-co" label={t('studio.checkOptions')} />
		<TextField bind:value={content.check.answer} id="et-ca" label={t('studio.checkAnswer')} />
		<TextField bind:value={content.check.hint} id="et-ch" label={t('studio.checkHint')} />
		<TextField bind:value={content.check.feedback} id="et-cf" label={t('studio.checkFeedback')} area />
		<button type="button" class="btn secondary" onclick={() => (content.check = null)}>{t('studio.checkRemove')}</button>
	{:else}
		<button type="button" class="btn secondary" onclick={addCheck}>{t('studio.checkAdd')}</button>
	{/if}
</fieldset>
